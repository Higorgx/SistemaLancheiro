//! O que cada loja pode usar (H152, D-107; pesquisa do painel, seção 5.1). A ordem é: interruptor
//! geral da plataforma, exceção da loja com prazo, plano, estado da assinatura e, por último, a
//! escolha do dono (os módulos da Configuração). Os nomes dos planos nunca aparecem no código.

use std::collections::{BTreeMap, HashMap};

use laravel::db;
use serde::Deserialize;

use crate::models::Modulos;
use crate::tenant::na_plataforma;

/// Funcionalidades que liga e desliga, com o nome que a tela mostra. São os módulos da loja.
pub const FUNCIONALIDADES: [(&str, &str); 10] = [
    ("impressao", "Impressão"),
    ("cardapio", "Cardápio digital"),
    ("delivery", "Delivery"),
    ("whatsapp", "WhatsApp"),
    ("pix", "Pix pela chave"),
    ("link", "Link de pagamento"),
    ("mesa", "Mesa"),
    ("perfis_personalizados", "Perfis personalizados"),
    ("cozinha_por_estacao", "Cozinha por estação"),
    ("fiscal", "Nota fiscal"),
];

/// Funcionalidades que ainda não existem no Lancheiro: ficam desabilitadas com o aviso, em
/// qualquer plano. A nota fiscal sai da lista quando a F13 entrar (D-98: adicional pago).
pub const AINDA_NAO_DISPONIVEIS: [&str; 1] = ["fiscal"];

/// Limites numéricos do plano.
pub const LIMITES: [(&str, &str); 1] = [("pessoas", "Pessoas com acesso")];

pub fn conhecida(chave: &str) -> bool {
    FUNCIONALIDADES
        .iter()
        .chain(LIMITES.iter())
        .any(|(conhecida, _)| *conhecida == chave)
}

#[derive(Debug, Default, Deserialize)]
pub struct Excecao {
    pub chave: String,
    pub liga: Option<bool>,
    pub limite: Option<i64>,
    pub ate: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct PlanoDaLoja {
    pub nome: String,
    pub funcionalidades: Vec<String>,
    pub limites: HashMap<String, i64>,
}

/// Tudo o que a plataforma diz sobre uma loja. Exceções vigentes, a mais nova primeiro.
#[derive(Debug, Default, Deserialize)]
pub struct Regras {
    pub desligadas: HashMap<String, String>,
    pub excecoes: Vec<Excecao>,
    pub plano: Option<PlanoDaLoja>,
    pub estado: Option<String>,
}

impl Regras {
    fn excecao(&self, chave: &str) -> Option<&Excecao> {
        self.excecoes.iter().find(|excecao| excecao.chave == chave)
    }

    /// Por que a loja não pode usar a funcionalidade; nada quando pode (falta só a escolha do dono).
    pub fn bloqueio(&self, chave: &str) -> Option<String> {
        if AINDA_NAO_DISPONIVEIS.contains(&chave) {
            return Some("Ainda não disponível.".to_string());
        }
        if self.desligadas.contains_key(chave) {
            return Some("Fora do ar para todas as lojas no momento.".to_string());
        }
        let excecao = self
            .excecao(chave)
            .and_then(|excecao| excecao.liga.map(|liga| (liga, &excecao.ate)));
        if let Some((false, ate)) = excecao {
            return Some(format!("Bloqueada pela plataforma até {ate}."));
        }
        let liberada = matches!(excecao, Some((true, _)));
        if let Some(plano) = &self.plano
            && !liberada
            && !plano.funcionalidades.iter().any(|incluida| incluida == chave)
        {
            return Some(format!("Não faz parte do plano {}.", plano.nome));
        }
        if self.estado.as_deref() == Some("suspensa") {
            return Some("Assinatura suspensa.".to_string());
        }
        None
    }

    /// Limite vigente; nenhum quando a loja ainda não tem plano ou o plano não limita.
    pub fn limite(&self, chave: &str) -> Option<i64> {
        self.excecao(chave)
            .and_then(|excecao| excecao.limite)
            .or_else(|| self.plano.as_ref()?.limites.get(chave).copied())
    }

    /// Motivo de cada funcionalidade bloqueada, para a Configuração mostrar em vez de esconder.
    pub fn bloqueios(&self) -> BTreeMap<&'static str, String> {
        FUNCIONALIDADES
            .iter()
            .filter_map(|(chave, _)| Some((*chave, self.bloqueio(chave)?)))
            .collect()
    }

    /// Módulos escolhidos pelo dono, desligados onde a plataforma bloqueia.
    pub fn aplicar(&self, modulos: Modulos) -> laravel::Result<Modulos> {
        let mut valores = serde_json::to_value(modulos)?;
        for chave in self.bloqueios().keys() {
            valores[*chave] = false.into();
        }
        Ok(serde_json::from_value(valores)?)
    }
}

pub async fn regras(loja: i64) -> laravel::Result<Regras> {
    let json = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT jsonb_build_object(
                 'desligadas', (SELECT coalesce(jsonb_object_agg(chave, motivo), jsonb_build_object())
                                FROM funcionalidades_desligadas),
                 'excecoes', (SELECT coalesce(jsonb_agg(jsonb_build_object(
                                  'chave', chave, 'liga', liga, 'limite', limite,
                                  'ate', to_char(valida_ate AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI'))
                                  ORDER BY created_at DESC, id DESC), jsonb_build_array())
                              FROM excecoes_da_loja WHERE loja_id = {loja} AND valida_ate > now()),
                 'plano', (SELECT jsonb_build_object('nome', p.nome, 'funcionalidades', p.funcionalidades,
                                                     'limites', p.limites)
                           FROM assinaturas a JOIN planos p ON p.id = a.plano_id WHERE a.loja_id = {loja}),
                 'estado', (SELECT estado FROM assinaturas WHERE loja_id = {loja})
             )::text"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    Ok(serde_json::from_str(json.as_deref().unwrap_or("{}"))?)
}

/// Recusa quando a loja já tem tantas pessoas com acesso quanto o plano permite (H152 CA3).
pub async fn vaga_para_pessoa(loja: i64) -> laravel::Result<Option<String>> {
    let Some(limite) = regras(loja).await?.limite("pessoas") else {
        return Ok(None);
    };
    let ativas = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT count(*) FROM vinculos_loja_usuario v JOIN users u ON u.id = v.usuario_id
             WHERE v.tenant_id = {loja} AND v.ativo AND NOT u.tecnico"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap_or(0);
    Ok((ativas >= limite)
        .then(|| format!("O plano da loja permite {limite} pessoas com acesso. Desative alguém ou troque de plano.")))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com_plano(funcionalidades: &[&str]) -> Regras {
        Regras {
            plano: Some(PlanoDaLoja {
                nome: "Balcão".into(),
                funcionalidades: funcionalidades.iter().map(|chave| chave.to_string()).collect(),
                limites: HashMap::from([("pessoas".to_string(), 3)]),
            }),
            estado: Some("ativa".into()),
            ..Regras::default()
        }
    }

    fn excecao(chave: &str, liga: Option<bool>, limite: Option<i64>) -> Excecao {
        Excecao {
            chave: chave.into(),
            liga,
            limite,
            ate: "17/12/2026 10:00".into(),
        }
    }

    #[test]
    fn plano_decide_quando_nada_mais_fala() {
        let regras = com_plano(&["impressao"]);
        assert_eq!(regras.bloqueio("impressao"), None);
        assert_eq!(
            regras.bloqueio("mesa").as_deref(),
            Some("Não faz parte do plano Balcão.")
        );
        assert_eq!(regras.limite("pessoas"), Some(3));
    }

    #[test]
    fn excecao_ganha_do_plano_e_o_interruptor_ganha_de_tudo() {
        let mut regras = com_plano(&["impressao"]);
        regras.excecoes = vec![
            excecao("mesa", Some(true), None),
            excecao("impressao", Some(false), None),
        ];
        assert_eq!(regras.bloqueio("mesa"), None);
        assert_eq!(
            regras.bloqueio("impressao").as_deref(),
            Some("Bloqueada pela plataforma até 17/12/2026 10:00.")
        );
        regras.desligadas.insert("mesa".into(), "Teste".into());
        assert_eq!(
            regras.bloqueio("mesa").as_deref(),
            Some("Fora do ar para todas as lojas no momento.")
        );
    }

    #[test]
    fn o_que_ainda_nao_existe_fica_desabilitado_em_qualquer_plano() {
        let mut regras = com_plano(&["fiscal"]);
        regras.excecoes = vec![excecao("fiscal", Some(true), None)];
        assert_eq!(regras.bloqueio("fiscal").as_deref(), Some("Ainda não disponível."));
        assert_eq!(
            Regras::default().bloqueio("fiscal").as_deref(),
            Some("Ainda não disponível.")
        );
    }

    #[test]
    fn suspensa_corta_mesmo_o_que_o_plano_tem() {
        let mut regras = com_plano(&["impressao"]);
        regras.estado = Some("suspensa".into());
        assert_eq!(regras.bloqueio("impressao").as_deref(), Some("Assinatura suspensa."));
    }

    #[test]
    fn limite_da_excecao_vale_sobre_o_do_plano_e_sem_plano_nao_ha_limite() {
        let mut regras = com_plano(&[]);
        regras.excecoes = vec![excecao("pessoas", None, Some(8))];
        assert_eq!(regras.limite("pessoas"), Some(8));
        assert_eq!(Regras::default().limite("pessoas"), None);
        assert_eq!(Regras::default().bloqueio("mesa"), None);
    }

    #[test]
    fn aplicar_desliga_so_o_bloqueado() {
        let regras = com_plano(&["impressao", "mesa"]);
        let todos = Modulos {
            mesa: true,
            impressao: true,
            whatsapp: true,
            ..Modulos::default()
        };
        let efetivos = regras.aplicar(todos).unwrap();
        assert!(efetivos.mesa && efetivos.impressao && !efetivos.whatsapp);
    }
}

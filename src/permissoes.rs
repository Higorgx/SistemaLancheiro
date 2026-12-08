//! Matriz de permissões de docs/requisitos.md, num ponto só (H19, RF-19).
//!
//! Cada linha da matriz vira uma ou mais permissões. O que depende do dado ("só as próprias vendas",
//! "só o caixa atribuído", limite de desconto, autorização na hora) fica com a regra de cada tela.

use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Permissao {
    Assinatura,
    Configuracao,
    Impressoras,
    PixAlterar,
    DadosFiscaisEditar,
    UsuariosGerenciar,
    VendedoresGerenciar,
    LucroVer,
    VendasVerTodas,
    VendasCriar,
    CaixaOperar,
    ProdutosVer,
    ProdutosEditar,
    EstoqueVer,
    EstoqueEditar,
    FinanceiroVer,
    FinanceiroLancar,
    FiscalEmitir,
    FiscalCancelar,
    FiscalExportar,
    Desconto,
    Cancelar,
    Estornar,
    Reabrir,
    Reimprimir,
    RelatoriosVer,
    RelatoriosExportar,
}

use Permissao::*;

const PROPRIETARIO: &[Permissao] = &[
    Assinatura,
    Configuracao,
    Impressoras,
    PixAlterar,
    DadosFiscaisEditar,
    UsuariosGerenciar,
    VendedoresGerenciar,
    LucroVer,
    VendasVerTodas,
    VendasCriar,
    CaixaOperar,
    ProdutosVer,
    ProdutosEditar,
    EstoqueVer,
    EstoqueEditar,
    FinanceiroVer,
    FinanceiroLancar,
    FiscalEmitir,
    FiscalCancelar,
    FiscalExportar,
    Desconto,
    Cancelar,
    Estornar,
    Reabrir,
    Reimprimir,
    RelatoriosVer,
    RelatoriosExportar,
];

// Lucro e margem só depois de o Proprietário liberar: fica fora até existir a liberação.
const GERENTE: &[Permissao] = &[
    Impressoras,
    VendedoresGerenciar,
    VendasVerTodas,
    VendasCriar,
    CaixaOperar,
    ProdutosVer,
    ProdutosEditar,
    EstoqueVer,
    EstoqueEditar,
    FinanceiroVer,
    FinanceiroLancar,
    FiscalEmitir,
    FiscalCancelar,
    FiscalExportar,
    Desconto,
    Cancelar,
    Estornar,
    Reabrir,
    Reimprimir,
    RelatoriosVer,
    RelatoriosExportar,
];

// Cancelar, estornar e reabrir só com autorização na hora (RN-03): não são permissões do Vendedor.
const VENDEDOR: &[Permissao] = &[
    VendasCriar,
    CaixaOperar,
    ProdutosVer,
    FiscalEmitir,
    Desconto,
    Reimprimir,
    RelatoriosVer,
];

const CONTADOR: &[Permissao] = &[
    VendasVerTodas,
    ProdutosVer,
    EstoqueVer,
    FinanceiroVer,
    FiscalExportar,
    RelatoriosVer,
    RelatoriosExportar,
];

/// Permissões de um perfil padrão pela chave. Chave desconhecida não tem permissão nenhuma.
pub fn da_matriz(chave: &str) -> &'static [Permissao] {
    match chave {
        "proprietario" => PROPRIETARIO,
        "gerente" => GERENTE,
        "vendedor" => VENDEDOR,
        "contador" => CONTADOR,
        _ => &[],
    }
}

/// O que um perfil criado pela loja pode receber: as permissões do Gerente. As exclusivas do
/// Proprietário (usuários, configuração, assinatura, Pix, dados fiscais, lucro) ficam fora (D-29).
pub fn personalizaveis() -> &'static [Permissao] {
    GERENTE
}

/// Nome gravado no banco para a permissão (o mesmo da página).
pub fn nome(permissao: Permissao) -> String {
    serde_json::to_value(permissao)
        .ok()
        .and_then(|valor| valor.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Lista gravada num perfil personalizado; nome desconhecido é ignorado, nunca vira permissão.
pub fn da_lista(nomes: &[String]) -> Vec<Permissao> {
    nomes
        .iter()
        .filter_map(|nome| serde_json::from_value(serde_json::Value::String(nome.clone())).ok())
        .filter(|permissao| personalizaveis().contains(permissao))
        .collect()
}

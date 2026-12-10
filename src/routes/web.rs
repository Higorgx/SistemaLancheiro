use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    abertura_da_loja, aberturas_de_mesa, aberturas_manuais, acertos_de_entrega, acessos_do_cardapio, agentes,
    ajustes_de_estoque, assinatura_da_loja, auditoria_da_plataforma, baixas_de_conta, cadastro, caixas,
    cancelamentos_de_conta, cardapio, cardapio_digital, categorias, chamados_da_mesa, chave_pix, clientes,
    codigos_de_login, codigos_de_pareamento, codigos_por_email, comandas, compras, comunicados_da_plataforma,
    conclusoes_de_inventario, conexoes_do_whatsapp, conferencias_de_estoque, configuracao_de_entrega,
    configuracao_do_whatsapp, configuracoes, contas, convites, convites_aceitos, correcoes_de_venda,
    cotacoes_de_entrega, cozinha, descartes_de_impressao, despesas, documentos_ativos, enderecos_da_loja,
    enderecos_de_cliente, entregadores, entregas, entregas_do_entregador, entregas_na_mesa, equipe_da_plataforma,
    estacoes, estacoes_das_categorias, eventos_de_cobranca, excecoes_da_loja, exportacoes_de_cliente,
    exportacoes_do_periodo, extensoes_de_teste, faixas_de_distancia, fechamentos_de_caixa, fichas_tecnicas,
    fluxos_de_caixa, fornecedores, fotos_de_produto, grupos_de_opcoes, horarios_do_cardapio, imagens_da_loja,
    impressoes, impressoes_pix, impressoras, insumos, inventarios, itens_do_combo, lancamentos, liberacoes_de_margem,
    liberacoes_de_mesa, limites_do_cardapio, lojas, lojas_ativas, lojas_da_plataforma, mensagens_do_whatsapp, mesas,
    modelos_aplicados, novas_tentativas_de_impressao, ordem_das_categorias, pagamentos_da_mesa, pagamentos_por_fora,
    painel, pausas_do_cardapio, pdv, pedidos_de_ajuda, pedidos_do_cardapio, pedidos_do_whatsapp, pedidos_prontos,
    perdas, perfis, planos_da_loja, planos_da_plataforma, pontos_de_impressao, pre_contas, produtos,
    reativacoes_da_loja, recusas_da_taxa, reenvios_de_convite, regra_de_estoque, reimpressoes, relatorio_de_caixa,
    relatorio_de_entregadores, relatorio_de_vendas, respostas_do_whatsapp, retiradas, segundo_fator_da_plataforma,
    seguranca, senhas, senhas_esquecidas, senhas_pelo_segundo_fator, senhas_redefinidas, separacao_por_estacao,
    sessions, sessoes_de_suporte, suspensoes_da_loja, sync_catalogo, sync_eventos, taxa_de_servico, taxas_por_bairro,
    telefones_do_cliente, tempos_de_entrega, tendencias, testes_bluetooth, usuarios, vendas, visao_geral_da_plataforma,
};
use crate::http::middleware::{exigir_loja, exigir_plataforma, limitar_webhook_por_loja};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/login/codigo", codigos_de_login::create);
        route.post("/login/codigo", codigos_de_login::store);
        route
            .post("/login/codigo-por-email", codigos_por_email::store)
            .middleware(Throttle::per_minute(5).bucket("codigo-por-email"));
        route.get("/cadastro", cadastro::create);
        route.post("/cadastro", cadastro::store);
        // Esqueci minha senha: link por e-mail, código do segundo fator ou pedido ao suporte.
        route.get("/esqueci-a-senha", senhas_esquecidas::create);
        route
            .post("/esqueci-a-senha", senhas_esquecidas::store)
            .middleware(Throttle::per_minute(5).bucket("esqueci-a-senha"));
        route
            .post("/esqueci-a-senha/codigo", senhas_pelo_segundo_fator::store)
            .middleware(Throttle::per_minute(10).bucket("senha-pelo-codigo"));
        route
            .post("/pedidos-de-ajuda", pedidos_de_ajuda::store)
            .middleware(Throttle::per_hour(5).bucket("pedido-de-ajuda"));
        route.get("/redefinir-senha/{token}", senhas_redefinidas::show);
        route.post("/redefinir-senha", senhas_redefinidas::store);
    });

    // Cardápio digital público, sem login (H64).
    route.get("/cardapio/{loja}", cardapio::show);
    route
        .post("/cardapio/{loja}/pedidos", pedidos_do_cardapio::store)
        .middleware(Throttle::per_minute(pedidos_do_cardapio::TETO_POR_IP_POR_MINUTO).bucket("cardapio"));
    route.get("/cardapio/{loja}/pedidos/{pedido}", pedidos_do_cardapio::show);
    route.get("/cardapio/{loja}/taxa", cotacoes_de_entrega::show);
    // Conta do cliente (D-124): pedir o código, acompanhar a confirmação, conferir o do e-mail, sair.
    route
        .post("/cardapio/{loja}/acesso", acessos_do_cardapio::store)
        .middleware(Throttle::per_minute(10).bucket("acesso-cardapio"));
    route.get("/cardapio/{loja}/acesso", acessos_do_cardapio::show);
    route
        .put("/cardapio/{loja}/acesso", acessos_do_cardapio::update)
        .middleware(Throttle::per_minute(10).bucket("codigo-cardapio"));
    route.delete("/cardapio/{loja}/acesso", acessos_do_cardapio::destroy);
    route
        .post("/cardapio/{loja}/chamados", chamados_da_mesa::store)
        .middleware(Throttle::per_minute(10).bucket("chamado-da-mesa"));
    route
        .post("/webhooks/cobranca", eventos_de_cobranca::store)
        .without_middleware::<PreventRequestForgery>()
        .middleware(Throttle::per_minute(600).bucket("webhook-cobranca"));
    route
        .post("/webhooks/whatsapp/{loja}", pedidos_do_whatsapp::store)
        .without_middleware::<PreventRequestForgery>()
        .middleware(limitar_webhook_por_loja)
        // ponytail: teto por IP alto, só contra varredura de lojas; o serviço local divide este teto.
        .middleware(Throttle::per_minute(1_200).bucket("webhook-whatsapp-ip"));

    // Link do entregador, sem login: o segredo vale para uma entrega só (H142).
    route.get("/entregador/{loja}/{entrega}", entregas_do_entregador::show);
    route
        .put("/entregador/{loja}/{entrega}", entregas_do_entregador::update)
        .middleware(Throttle::per_minute(30).bucket("entregador"));

    // Aceite do convite: quem aceita pode ainda não ter conta (H20).
    route.get("/convites/{loja}/{segredo}", convites_aceitos::show);
    route.post("/convites/{loja}/{segredo}", convites_aceitos::store);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.delete("/suporte", sessoes_de_suporte::destroy);
        route.get("/lojas", lojas_ativas::index);
        route.post("/lojas/ativa", lojas_ativas::store);
        route.get("/lojas/nova", lojas::create);
        route.post("/lojas", lojas::store);
        route.get("/plataforma/seguranca", segundo_fator_da_plataforma::edit);
        route.post("/plataforma/seguranca", segundo_fator_da_plataforma::store);
        route.middleware(exigir_plataforma).group(|route| {
            route.get("/plataforma", lojas_da_plataforma::index);
            route.get("/plataforma/visao-geral", visao_geral_da_plataforma::index);
            route.get("/plataforma/lojas/{loja}", lojas_da_plataforma::show);
            route.post("/plataforma/lojas/{loja}/excecoes", excecoes_da_loja::store);
            route.put("/plataforma/lojas/{loja}/plano", planos_da_loja::update);
            route.post("/plataforma/lojas/{loja}/suporte", sessoes_de_suporte::store);
            route.post("/plataforma/lojas/{loja}/extensoes-de-teste", extensoes_de_teste::store);
            route.post("/plataforma/lojas/{loja}/suspensao", suspensoes_da_loja::store);
            route.post("/plataforma/lojas/{loja}/reativacao", reativacoes_da_loja::store);
            route.post(
                "/plataforma/lojas/{loja}/pagamentos-por-fora",
                pagamentos_por_fora::store,
            );
            route.get("/plataforma/planos", planos_da_plataforma::index);
            route.post("/plataforma/planos", planos_da_plataforma::store);
            route.put("/plataforma/planos/{plano}", planos_da_plataforma::update);
            route.put("/plataforma/interruptores/{chave}", planos_da_plataforma::interruptor);
            route.get("/plataforma/equipe", equipe_da_plataforma::index);
            route.post("/plataforma/equipe", equipe_da_plataforma::store);
            route.put("/plataforma/equipe/{pessoa}", equipe_da_plataforma::update);
            route.get("/plataforma/auditoria", auditoria_da_plataforma::index);
            route.get("/plataforma/comunicados", comunicados_da_plataforma::index);
            route.post("/plataforma/comunicados", comunicados_da_plataforma::store);
            route.delete(
                "/plataforma/comunicados/{comunicado}",
                comunicados_da_plataforma::destroy,
            );
        });

        route.middleware(exigir_loja).group(|route| {
            route.get("/", painel::index);
            route.get("/assinatura", assinatura_da_loja::show);
            route.put("/assinatura", assinatura_da_loja::update);
            route.get("/pdv", pdv::index);
            route.get("/caixa", caixas::index);
            route.post("/caixas", caixas::store);
            route.post("/caixas/{caixa}/fechamento", fechamentos_de_caixa::store);
            route.get("/cozinha", cozinha::index);
            route.put("/cozinha/{pedido}/pronto", pedidos_prontos::update);
            route.delete("/cozinha/{pedido}/pronto", pedidos_prontos::destroy);
            route.get("/senhas", senhas::index);
            route.get("/configuracoes", configuracoes::edit);
            route.put("/configuracoes", configuracoes::update);
            route.get("/pix", chave_pix::edit);
            route.put("/pix", chave_pix::update);
            route.post("/pix/impressoes", impressoes_pix::store);
            route.get("/impressoras", impressoras::index);
            route.get("/impressoras/teste-bluetooth", testes_bluetooth::show);
            route.post("/impressoras", impressoras::store);
            route.put("/impressoras/{impressora}", impressoras::update);
            route.put("/pontos-de-impressao", pontos_de_impressao::update);
            route.put("/documentos-ativos", documentos_ativos::update);
            route.post("/codigos-de-pareamento", codigos_de_pareamento::store);
            route.post(
                "/impressoes/{documento}/nova-tentativa",
                novas_tentativas_de_impressao::store,
            );
            route.post("/impressoes/{documento}/descarte", descartes_de_impressao::store);
            route.get("/impressoes", impressoes::index);
            route.post("/impressoes/{documento}/reimpressao", reimpressoes::store);
            route.delete("/agentes/{agente}", agentes::destroy);
            route.post("/estacoes", estacoes::store);
            route.put("/estacoes/{estacao}", estacoes::update);
            route.put("/separacao-por-estacao", separacao_por_estacao::update);
            route.put("/categorias/{categoria}/estacao", estacoes_das_categorias::update);
            route.post("/configuracoes/modelo", modelos_aplicados::store);
            route.put("/configuracoes/endereco", enderecos_da_loja::update);
            route.put("/configuracoes/taxa-de-servico", taxa_de_servico::update);
            route.put("/configuracoes/abertura", abertura_da_loja::update);
            route.post("/abertura", aberturas_manuais::store);
            route.delete("/abertura", aberturas_manuais::destroy);
            route.post("/configuracoes/imagens/{imagem}", imagens_da_loja::store);
            route.delete("/configuracoes/imagens/{imagem}", imagens_da_loja::destroy);
            route.post("/sync/eventos", sync_eventos::store);
            route.get("/sync/catalogo", sync_catalogo::index);
            route.get("/usuarios", usuarios::index);
            route.put("/usuarios/{vinculo}", usuarios::update);
            route.post("/convites", convites::store);
            route.post("/convites/{convite}/reenvio", reenvios_de_convite::store);
            route.get("/seguranca", seguranca::edit);
            route.post("/seguranca/segundo-fator", seguranca::store);
            route.get("/perfis", perfis::index);
            route.post("/perfis", perfis::store);
            route.get("/clientes", clientes::index);
            route.post("/clientes", clientes::store);
            route.get("/clientes/{cliente}", clientes::show);
            route.delete("/clientes/{cliente}", clientes::destroy);
            route.get("/clientes/{cliente}/exportacao", exportacoes_de_cliente::show);
            route.post("/clientes/{cliente}/enderecos", enderecos_de_cliente::store);
            route.put("/clientes/{cliente}/telefones", telefones_do_cliente::update);
            route.get("/vendas", vendas::index);
            route.get("/vendas/{venda}", vendas::show);
            route.post("/vendas/{venda}/correcoes", correcoes_de_venda::store);
            route.get("/categorias", categorias::index);
            route.post("/categorias", categorias::store);
            route.put("/categorias/ordem", ordem_das_categorias::update);
            route.put("/categorias/{categoria}", categorias::update);
            route.delete("/categorias/{categoria}", categorias::destroy);
            route.get("/entrega", configuracao_de_entrega::edit);
            route.put("/entrega", configuracao_de_entrega::update);
            route.put("/entrega/tempos", tempos_de_entrega::update);
            route.post("/taxas-por-bairro", taxas_por_bairro::store);
            route.delete("/taxas-por-bairro/{taxa}", taxas_por_bairro::destroy);
            route.post("/faixas-de-distancia", faixas_de_distancia::store);
            route.delete("/faixas-de-distancia/{faixa}", faixas_de_distancia::destroy);
            route.post("/entregadores", entregadores::store);
            route.put("/entregadores/{entregador}", entregadores::update);
            route.get("/mesas", mesas::index);
            route.post("/mesas", mesas::store);
            route.post("/mesas/{mesa}/abertura", aberturas_de_mesa::store);
            route.get("/mesas/{mesa}", mesas::show);
            route.post("/mesas/{mesa}/comandas", comandas::store);
            route.post("/mesas/{mesa}/pagamentos", pagamentos_da_mesa::store);
            route.post("/mesas/{mesa}/pre-conta", pre_contas::store);
            route.post("/mesas/{mesa}/liberacao", liberacoes_de_mesa::store);
            route.delete("/mesas/{mesa}/chamado", chamados_da_mesa::destroy);
            route.post("/entregas-na-mesa/{venda}", entregas_na_mesa::store);
            route.post("/comandas/{comanda}/recusa-da-taxa", recusas_da_taxa::store);
            route.delete("/comandas/{comanda}/recusa-da-taxa", recusas_da_taxa::destroy);
            route.post("/comandas/{comanda}/lancamentos", lancamentos::store);
            route.get("/entregas", entregas::index);
            route.put("/entregas/{venda}", entregas::update);
            route.post("/entregas/{venda}/acerto", acertos_de_entrega::store);
            route.post("/retiradas/{venda}", retiradas::store);
            route.get("/whatsapp", configuracao_do_whatsapp::edit);
            route.get("/whatsapp/mensagens", mensagens_do_whatsapp::index);
            route.put("/whatsapp/resposta", respostas_do_whatsapp::update);
            route.post("/whatsapp/conexao", conexoes_do_whatsapp::store);
            route.delete("/whatsapp/conexao", conexoes_do_whatsapp::destroy);
            route.put("/whatsapp", configuracao_do_whatsapp::update);
            route.get("/cardapio-digital", cardapio_digital::edit);
            route.put("/cardapio-digital", cardapio_digital::update);
            route.put("/cardapio-digital/horarios", horarios_do_cardapio::update);
            route.put("/cardapio-digital/limites", limites_do_cardapio::update);
            route.post("/cardapio-digital/pausa", pausas_do_cardapio::store);
            route.delete("/cardapio-digital/pausa", pausas_do_cardapio::destroy);
            route.get("/produtos", produtos::index);
            route.post("/produtos", produtos::store);
            route.get("/produtos/{produto}/editar", produtos::edit);
            route.put("/produtos/{produto}", produtos::update);
            route.post("/produtos/{produto}/grupos", grupos_de_opcoes::store);
            route.put("/produtos/{produto}/itens-do-combo", itens_do_combo::update);
            route.post("/produtos/{produto}/foto", fotos_de_produto::store);
            route.delete("/produtos/{produto}/foto", fotos_de_produto::destroy);
            route.put("/produtos/{produto}/ficha-tecnica", fichas_tecnicas::update);
            route.put("/opcoes/{opcao}/ficha-tecnica", fichas_tecnicas::update_da_opcao);
            route.get("/insumos", insumos::index);
            route.post("/insumos", insumos::store);
            route.put("/insumos/{insumo}", insumos::update);
            route.get("/insumos/{insumo}", insumos::show);
            route.post("/insumos/{insumo}/perdas", perdas::store);
            route.post("/insumos/{insumo}/ajustes", ajustes_de_estoque::store);
            route.get("/inventarios", inventarios::index);
            route.post("/inventarios", inventarios::store);
            route.get("/inventarios/{inventario}", inventarios::show);
            route.put("/inventarios/{inventario}", inventarios::update);
            route.post("/inventarios/{inventario}/conclusao", conclusoes_de_inventario::store);
            route.put("/regra-de-estoque", regra_de_estoque::update);
            route.post("/estoque/conferencia", conferencias_de_estoque::store);
            route.get("/fornecedores", fornecedores::index);
            route.post("/fornecedores", fornecedores::store);
            route.get("/fornecedores/{fornecedor}", fornecedores::show);
            route.put("/fornecedores/{fornecedor}", fornecedores::update);
            route.get("/compras", compras::index);
            route.post("/compras", compras::store);
            route.get("/contas", contas::index);
            route.get("/fluxo-de-caixa", fluxos_de_caixa::index);
            route.get("/relatorios/tendencias", tendencias::index);
            route.get("/relatorios/vendas", relatorio_de_vendas::index);
            route.get("/relatorios/caixa", relatorio_de_caixa::index);
            route.get("/relatorios/entregadores", relatorio_de_entregadores::index);
            route.put("/relatorios/margem-do-gerente", liberacoes_de_margem::update);
            route.get("/relatorios/exportacoes/{tipo}", exportacoes_do_periodo::show);
            route.post("/despesas", despesas::store);
            route.post("/contas", contas::store);
            route.post("/contas/{conta}/baixas", baixas_de_conta::store);
            route.post("/contas/{conta}/cancelamento", cancelamentos_de_conta::store);
            route.put("/grupos-de-opcoes/{grupo}", grupos_de_opcoes::update);
            route.delete("/grupos-de-opcoes/{grupo}", grupos_de_opcoes::destroy);
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

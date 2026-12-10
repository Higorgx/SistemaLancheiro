import '@inertiajs/core';

export interface Usuario {
    id: number;
    nome: string;
    email: string;
}

export interface Loja {
    id: number;
    nome: string;
    public_id: string;
}

/** Chaves de perfil da matriz de permissões (docs/requisitos.md). */
export type ChavePerfil = 'proprietario' | 'gerente' | 'vendedor' | 'contador';

/** Permissões da matriz (src/permissoes.rs). Na página servem só para esconder o que a pessoa não pode usar. */
export type Permissao =
    | 'assinatura'
    | 'configuracao'
    | 'impressoras'
    | 'pix_alterar'
    | 'dados_fiscais_editar'
    | 'usuarios_gerenciar'
    | 'vendedores_gerenciar'
    | 'lucro_ver'
    | 'vendas_ver_todas'
    | 'vendas_criar'
    | 'caixa_operar'
    | 'produtos_ver'
    | 'produtos_editar'
    | 'estoque_ver'
    | 'estoque_editar'
    | 'financeiro_ver'
    | 'financeiro_lancar'
    | 'fiscal_emitir'
    | 'fiscal_cancelar'
    | 'fiscal_exportar'
    | 'desconto'
    | 'cancelar'
    | 'estornar'
    | 'reabrir'
    | 'reimprimir'
    | 'relatorios_ver'
    | 'relatorios_exportar';

export interface PerfilNaLoja {
    chave: ChavePerfil | null;
    nome: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            auth: {
                usuario: Usuario | null;
                loja: Loja | null;
                /** URL do logo da loja ativa, quando tem. */
                logo: string | null;
                lojas: Loja[];
                perfil: PerfilNaLoja | null;
                permissoes: Permissao[];
                caixa: string | null;
                /** Módulos ligados na loja (src/models/configuracao.rs); só para esconder telas. */
                modulos: Record<string, boolean> | null;
                /** Estado do WhatsApp por QR Code; nulo nos outros modos (H97). */
                whatsapp: 'desconectado' | 'conectando' | 'qrcode' | 'conectado' | 'reconectando' | null;
                /** Papel na equipe da plataforma (H150); nulo para quem não é da equipe. */
                plataforma: 'dono' | 'financeiro' | 'suporte' | null;
                /** Comunicados da plataforma no ar para a loja (H158). */
                comunicados: { id: number; texto: string }[];
                /** Sessão de suporte em andamento (H155): faixa com a loja e a hora do fim. */
                suporte: { loja: string; ate: string } | null;
                /** Situação da assinatura da loja e a faixa do topo (H154); nulo fora de loja ou sem assinatura. */
                assinatura: { estado: string; faixa: string | null } | null;
                /** Loja aberta, fechada ou pausada para o cardápio (H180); nulo sem o módulo. */
                funcionamento: {
                    aberto: boolean;
                    texto: string;
                    pausado: boolean;
                    modo: 'automatica' | 'manual';
                } | null;
            };
            status: string | null;
        };
        flashDataType: {
            aviso?: string;
            /** Código de pareamento do agente de impressão; aparece uma vez (H44). */
            codigo_pareamento?: string;
        };
    }
}

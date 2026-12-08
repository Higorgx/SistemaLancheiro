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
                lojas: Loja[];
                perfil: PerfilNaLoja | null;
                caixa: string | null;
            };
            status: string | null;
        };
    }
}

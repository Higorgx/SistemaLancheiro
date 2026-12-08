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

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            auth: {
                usuario: Usuario | null;
                loja: Loja | null;
                lojas: Loja[];
                caixa: string | null;
            };
        };
    }
}

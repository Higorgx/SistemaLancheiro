import '@inertiajs/core';

export interface Usuario {
    id: number;
    nome: string;
}

export interface Loja {
    id: number;
    nome: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            auth: {
                usuario: Usuario | null;
                loja: Loja | null;
                caixa: string | null;
            };
        };
    }
}

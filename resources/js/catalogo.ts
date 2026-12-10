// Catálogo da loja guardado no aparelho para o PDV vender sem esperar o servidor (H30, H31, D-07).

import { useEffect, useState } from 'react';

export interface Categoria {
    id: number;
    nome: string;
    ordem: number;
}

export interface Produto {
    id: number;
    categoria_id: number;
    nome: string;
    preco_centavos: number;
    disponivel: boolean;
    combo: boolean;
    /** O que vai no produto, como a loja escreveu ("Pão, carne 150 g, queijo"). */
    ingredientes?: string | null;
    /** Foto do produto, quando a loja cadastrou. */
    foto_url?: string | null;
}

export interface Opcao {
    id: number;
    nome: string;
    preco_centavos: number;
    /** Escolha de combo: a opção é este produto da loja. */
    produto_id: number | null;
}

export interface Grupo {
    id: number;
    produto_id: number;
    nome: string;
    minimo: number;
    maximo: number;
    opcoes: Opcao[];
}

export interface ItemDoCombo {
    combo_id: number;
    produto_id: number;
    quantidade: number;
}

export interface Catalogo {
    versao: number;
    categorias: Categoria[];
    produtos: Produto[];
    grupos: Grupo[];
    itens_do_combo: ItemDoCombo[];
}

const chave = (loja: number) => `lancheiro:catalogo:${loja}`;

// ponytail: localStorage, que basta para o cardápio de uma lanchonete; IndexedDB se passar de 1 MB.
function guardado(loja: number | undefined): Catalogo | null {
    if (loja === undefined) return null;
    try {
        const texto = localStorage.getItem(chave(loja));
        return texto ? (JSON.parse(texto) as Catalogo) : null;
    } catch {
        return null;
    }
}

/**
 * Catálogo da loja: o guardado no aparelho na hora, e o servidor consultado em seguida e a cada
 * 30 segundos. Só vem catálogo novo quando a versão da loja passou da guardada (204 quando não).
 * Sem internet, fica o guardado.
 */
export function useCatalogo(loja: number | undefined): Catalogo | null {
    const [catalogo, setCatalogo] = useState(() => guardado(loja));

    useEffect(() => {
        if (loja === undefined) return;
        setCatalogo(guardado(loja));
        let ativo = true;
        const buscar = async () => {
            const atual = guardado(loja);
            try {
                const resposta = await fetch(atual ? `/sync/catalogo?versao=${atual.versao}` : '/sync/catalogo', {
                    headers: { Accept: 'application/json' },
                    credentials: 'same-origin',
                });
                if (resposta.status !== 200) return;
                const novo = (await resposta.json()) as Catalogo;
                localStorage.setItem(chave(loja), JSON.stringify(novo));
                if (ativo) setCatalogo(novo);
            } catch {
                // Sem internet ou sessão vencida: segue o catálogo guardado.
            }
        };
        void buscar();
        const intervalo = window.setInterval(() => void buscar(), 30_000);
        const aoVoltar = () => void buscar();
        window.addEventListener('online', aoVoltar);
        return () => {
            ativo = false;
            window.clearInterval(intervalo);
            window.removeEventListener('online', aoVoltar);
        };
    }, [loja]);

    return catalogo;
}

/** Texto sem acento e em minúsculas, para a busca achar "acai" em "Açaí". */
export function semAcento(texto: string): string {
    return texto
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLowerCase();
}

/** Último pedido do cardápio confirmado neste aparelho, por loja: o "Pedir de novo" (H124). */
export const chaveDoUltimoPedido = (link: string) => `lancheiro:ultimo-pedido:${link}`;

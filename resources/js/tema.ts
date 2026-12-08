// Tema e preferências da pessoa neste aparelho (docs/design.md, 12 e 13).
// A escolha fica no localStorage por pessoa; o script do <head> em resources/views/app.html
// aplica a mesma regra antes da primeira pintura, lendo `lancheiro.usuario`.

import { useEffect, useState } from 'react';

export type Tema = 'claro' | 'escuro' | 'sistema';

const PESSOA = 'lancheiro.usuario';
const ESCURO = '(prefers-color-scheme: dark)';

function ler(chave: string): string | null {
    try {
        return localStorage.getItem(chave);
    } catch {
        return null;
    }
}

function gravar(chave: string, valor: string) {
    try {
        localStorage.setItem(chave, valor);
    } catch {
        // Navegação privada sem armazenamento: a escolha vale só até recarregar.
    }
}

function temaGuardado(pessoa: number): Tema {
    const tema = ler(`lancheiro.tema.${pessoa}`);
    return tema === 'claro' || tema === 'escuro' ? tema : 'sistema';
}

/** Duração de um token de movimento em milissegundos, lida do CSS (docs/design.md, 15). */
export function duracao(token: '--duracao-toque' | '--duracao-entra' | '--duracao-tela'): number {
    return parseFloat(getComputedStyle(document.documentElement).getPropertyValue(token)) || 0;
}

/** A barra do navegador no celular acompanha o fundo do tema. */
function pintarBarraDoNavegador() {
    const fundo = getComputedStyle(document.documentElement).getPropertyValue('--color-balcao').trim();
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', fundo);
}

function aplicar(tema: Tema, animar: boolean) {
    const raiz = document.documentElement;
    const efetivo = tema === 'sistema' ? (matchMedia(ESCURO).matches ? 'escuro' : 'claro') : tema;
    if (raiz.dataset.tema === efetivo) return pintarBarraDoNavegador();
    if (animar) {
        raiz.classList.add('trocando-tema');
        window.setTimeout(() => raiz.classList.remove('trocando-tema'), duracao('--duracao-tela'));
    }
    raiz.dataset.tema = efetivo;
    pintarBarraDoNavegador();
}

/** Tema escolhido pela pessoa: aplica ao entrar, acompanha o sistema e troca com transição de cor. */
export function useTema(pessoa: number | undefined): [Tema, (tema: Tema) => void] {
    const [tema, setTema] = useState<Tema>(() => (pessoa ? temaGuardado(pessoa) : 'sistema'));
    const [dono, setDono] = useState(pessoa);
    if (dono !== pessoa) {
        setDono(pessoa);
        setTema(pessoa ? temaGuardado(pessoa) : 'sistema');
    }

    useEffect(() => {
        if (pessoa) gravar(PESSOA, String(pessoa));
        aplicar(tema, false);
        if (tema !== 'sistema') return;
        const consulta = matchMedia(ESCURO);
        const mudou = () => aplicar('sistema', true);
        consulta.addEventListener('change', mudou);
        return () => consulta.removeEventListener('change', mudou);
    }, [pessoa, tema]);

    const escolher = (novo: Tema) => {
        if (pessoa) gravar(`lancheiro.tema.${pessoa}`, novo);
        aplicar(novo, true);
        setTema(novo);
    };

    return [tema, escolher];
}

/** Menu lateral aberto ou recolhido, lembrado por pessoa neste aparelho. */
export function useMenuRecolhido(pessoa: number | undefined): [boolean, () => void] {
    const chave = `lancheiro.menu.${pessoa ?? 0}`;
    const [recolhido, setRecolhido] = useState(() => ler(chave) === 'recolhido');

    const alternar = () => {
        gravar(chave, recolhido ? 'aberto' : 'recolhido');
        setRecolhido(!recolhido);
    };

    return [recolhido, alternar];
}

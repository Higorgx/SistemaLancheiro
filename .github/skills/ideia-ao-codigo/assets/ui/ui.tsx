// Peças básicas de tela: botão, campo, selo, aviso, carregando, cabeçalho de página e vazio.
// Só tokens por papel (tokens.css). A identidade do produto entra pelos tokens, não aqui.

import { Link } from '@inertiajs/react';
import { Fragment, useEffect, useId, type ButtonHTMLAttributes, type InputHTMLAttributes, type ReactNode, type Ref } from 'react';

type Variante = 'principal' | 'secundario' | 'destrutivo' | 'confirmar-destrutivo';

const VARIANTES: Record<Variante, string> = {
    // Um botão principal por tela.
    principal: 'bg-acao text-sobre-acao border-acao enabled:hover:brightness-95',
    secundario: 'bg-superficie text-texto border-texto enabled:hover:bg-fundo disabled:border-linha',
    destrutivo: 'bg-superficie text-erro border-erro enabled:hover:bg-fundo disabled:border-linha',
    // Fundo de erro só no botão que confirma a ação destrutiva.
    'confirmar-destrutivo': 'bg-erro text-sobre-erro border-erro enabled:hover:brightness-95 disabled:border-linha',
};

/** Classes do botão, para links que precisam parecer botão sem ser `<button>`. */
export function classesDeBotao(variante: Variante = 'secundario') {
    return `inline-flex min-h-11 items-center justify-center gap-2 rounded-ui border-[1.5px] px-4 text-item font-bold transition-[filter,background-color] duration-(--duracao-toque) ease-toque ${VARIANTES[variante]} disabled:cursor-not-allowed disabled:bg-fundo disabled:text-suave disabled:brightness-100`;
}

interface BotaoProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    variante?: Variante;
    /** Atalho de teclado escrito no botão, como "F2". */
    atalho?: string;
}

export function Botao({ variante = 'secundario', atalho, className = '', children, ...resto }: BotaoProps) {
    return (
        <button type="button" data-variante={variante} className={`${classesDeBotao(variante)} ${className}`} {...resto}>
            {atalho && <span className="text-apoio font-semibold">{atalho}</span>}
            {children}
        </button>
    );
}

interface CampoProps extends InputHTMLAttributes<HTMLInputElement> {
    ref?: Ref<HTMLInputElement>;
    rotulo: string;
    ajuda?: string;
    erro?: string;
}

/** Rótulo sempre visível, ajuda e erro ligados ao campo por `aria-describedby`. */
export function Campo({ rotulo, ajuda, erro, className = '', ...resto }: CampoProps) {
    const id = useId();
    const descricao = erro || ajuda ? `${id}-descricao` : undefined;

    return (
        <div className={`flex flex-col gap-1 ${className}`}>
            <label htmlFor={id} className="font-semibold">
                {rotulo}
            </label>
            <input
                id={id}
                aria-invalid={erro ? true : undefined}
                aria-describedby={descricao}
                className={`min-h-11 rounded-ui border-[1.5px] bg-superficie px-3 text-corpo text-texto placeholder:text-suave hover:border-texto disabled:bg-fundo disabled:text-suave ${erro ? 'border-erro' : 'border-suave'}`}
                {...resto}
            />
            {descricao && (
                <p id={descricao} className={`text-apoio ${erro ? 'text-erro' : 'text-suave'}`}>
                    {erro ?? ajuda}
                </p>
            )}
        </div>
    );
}

/** Leva o foco ao primeiro campo com erro quando chegam erros novos do servidor. */
export function FocoNoPrimeiroErro({ erros }: { erros: Record<string, string> }) {
    useEffect(() => {
        if (Object.keys(erros).length > 0) document.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [erros]);
    return null;
}

type Tom = 'erro' | 'aviso' | 'sucesso' | 'informacao';

const BORDAS: Record<Tom | 'neutro', string> = {
    erro: 'border-erro text-erro',
    aviso: 'border-aviso text-aviso',
    sucesso: 'border-sucesso text-sucesso',
    informacao: 'border-informacao text-informacao',
    neutro: 'border-dashed border-suave text-suave',
};

/** Estado nunca só por cor: o selo sempre tem a palavra escrita. */
export function Selo({ tom = 'neutro', children }: { tom?: Tom | 'neutro'; children: string }) {
    return (
        <span data-tom={tom} className={`inline-flex items-center rounded-ui border-[1.5px] px-2 text-apoio font-semibold ${BORDAS[tom]}`}>
            {children}
        </span>
    );
}

const BORDA_DO_AVISO: Record<Tom, string> = {
    erro: 'border-erro',
    aviso: 'border-aviso',
    sucesso: 'border-sucesso',
    informacao: 'border-informacao',
};

/** Aviso dentro da página, com a ação que resolve ao lado. */
export function Aviso({ tom, children, acao }: { tom: Tom; children: ReactNode; acao?: ReactNode }) {
    return (
        <div
            role={tom === 'erro' ? 'alert' : 'status'}
            data-tom={tom}
            className={`flex flex-wrap items-center gap-4 border-l-[6px] bg-superficie px-4 py-3 ${BORDA_DO_AVISO[tom]}`}
        >
            <div className="max-w-[70ch] flex-1">{children}</div>
            {acao}
        </div>
    );
}

export function Carregando({ texto = 'Carregando' }: { texto?: string }) {
    return (
        <p role="status" aria-live="polite" className="text-suave">
            {texto}…
        </p>
    );
}

/** Lugar do que ainda carrega, com a forma do conteúdo. Pulsa só na opacidade. */
export function Esqueleto({ linhas = 3, rotulo = 'Carregando' }: { linhas?: number; rotulo?: string }) {
    return (
        <div role="status" aria-label={rotulo} className="flex flex-col gap-3">
            {Array.from({ length: linhas }, (_, indice) => (
                <div key={indice} className="h-5 animate-pulse rounded-ui bg-linha" style={{ width: `${90 - indice * 18}%` }} />
            ))}
        </div>
    );
}

interface Trecho {
    rotulo: string;
    href?: string;
}

/** Cabeçalho de toda página da retaguarda: caminho, título, linha de apoio e a ação principal. */
export function CabecalhoPagina({ titulo, caminho = [], apoio, acao }: { titulo: string; caminho?: Trecho[]; apoio?: string; acao?: ReactNode }) {
    return (
        <header className="flex flex-wrap items-end justify-between gap-4">
            <div className="flex min-w-0 flex-col gap-1">
                {caminho.length > 0 && (
                    <nav aria-label="Caminho">
                        <ol className="flex flex-wrap gap-2 text-apoio text-suave">
                            {caminho.map((trecho) => (
                                <Fragment key={trecho.rotulo}>
                                    <li>
                                        {trecho.href ? (
                                            <Link href={trecho.href} className="underline underline-offset-4 hover:text-texto">
                                                {trecho.rotulo}
                                            </Link>
                                        ) : (
                                            trecho.rotulo
                                        )}
                                    </li>
                                    <li aria-hidden="true">/</li>
                                </Fragment>
                            ))}
                        </ol>
                    </nav>
                )}
                <h1 className="text-titulo font-bold">{titulo}</h1>
                {apoio && <p className="text-suave">{apoio}</p>}
            </div>
            {acao}
        </header>
    );
}

/** Link para quem usa teclado pular o menu. A moldura põe `id="conteudo"` no `<main>`. */
export function PularParaConteudo() {
    return (
        <a href="#conteudo" className="sr-only z-20 bg-superficie px-4 py-3 font-bold focus:not-sr-only focus:fixed focus:top-2 focus:left-2">
            Pular para o conteúdo
        </a>
    );
}

/** Vazio diz o que falta e, se o perfil puder, traz o botão do próximo passo. */
export function Vazio({ titulo, children, acao }: { titulo: string; children?: ReactNode; acao?: ReactNode }) {
    return (
        <div className="flex max-w-[70ch] flex-col items-start gap-2 py-6">
            <p className="text-item font-bold">{titulo}</p>
            {children && <div className="text-suave">{children}</div>}
            {acao && <div className="pt-2">{acao}</div>}
        </div>
    );
}

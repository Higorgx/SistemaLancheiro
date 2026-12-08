import { useId, type ButtonHTMLAttributes, type InputHTMLAttributes, type ReactNode } from 'react';

type Variante = 'principal' | 'secundario' | 'destrutivo';

const VARIANTES: Record<Variante, string> = {
    // Um botão principal por tela (docs/design.md, 2).
    principal: 'bg-mostarda text-chapa enabled:hover:brightness-95',
    secundario: 'bg-papel text-chapa border-[1.5px] border-chapa enabled:hover:bg-balcao',
    destrutivo: 'bg-papel text-ketchup border-[1.5px] border-ketchup enabled:hover:bg-balcao',
};

interface BotaoProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    variante?: Variante;
    atalho?: string;
}

export function Botao({ variante = 'secundario', atalho, className = '', children, ...resto }: BotaoProps) {
    return (
        <button
            type="button"
            data-variante={variante}
            className={`inline-flex min-h-11 items-center gap-2 rounded-ui px-4 text-produto font-bold disabled:cursor-not-allowed disabled:opacity-55 ${VARIANTES[variante]} ${className}`}
            {...resto}
        >
            {atalho && <span className="text-apoio font-semibold">{atalho}</span>}
            {children}
        </button>
    );
}

interface CampoProps extends InputHTMLAttributes<HTMLInputElement> {
    rotulo: string;
    ajuda?: string;
    erro?: string;
}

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
                className={`min-h-11 rounded-ui border bg-papel px-3 text-corpo disabled:bg-balcao ${erro ? 'border-ketchup' : 'border-linha'}`}
                {...resto}
            />
            {descricao && (
                <p id={descricao} className={`text-apoio ${erro ? 'text-ketchup' : 'text-chapa-suave'}`}>
                    {erro ?? ajuda}
                </p>
            )}
        </div>
    );
}

export type Estado = 'feita' | 'andamento' | 'pendente' | 'bloqueada' | 'adiada';

const SELOS: Record<Estado, { texto: string; classe: string }> = {
    feita: { texto: 'Feita', classe: 'border-alface text-alface' },
    andamento: { texto: 'Em andamento', classe: 'border-mostarda bg-mostarda text-chapa' },
    pendente: { texto: 'Pendente', classe: 'border-dashed border-chapa-suave text-chapa-suave' },
    bloqueada: { texto: 'Bloqueada', classe: 'border-ketchup text-ketchup' },
    adiada: { texto: 'Adiada', classe: 'border-mostarda-escura text-mostarda-escura' },
};

export function Selo({ estado, children }: { estado: Estado; children?: ReactNode }) {
    const selo = SELOS[estado];

    return (
        <span
            data-estado={estado}
            className={`inline-flex items-center rounded-ui border-[1.5px] px-2 text-apoio font-semibold ${selo.classe}`}
        >
            {children ?? selo.texto}
        </span>
    );
}

type Tom = 'erro' | 'atencao' | 'sucesso' | 'informacao';

const TONS: Record<Tom, string> = {
    erro: 'border-ketchup',
    atencao: 'border-mostarda',
    sucesso: 'border-alface',
    informacao: 'border-azulejo',
};

export function Aviso({ tom, children, acao }: { tom: Tom; children: ReactNode; acao?: ReactNode }) {
    return (
        <div
            role={tom === 'erro' ? 'alert' : 'status'}
            data-tom={tom}
            className={`flex flex-wrap items-center gap-4 border-l-[6px] bg-papel px-4 py-3 ${TONS[tom]}`}
        >
            <div className="max-w-[70ch] flex-1">{children}</div>
            {acao}
        </div>
    );
}

interface ComandaProps {
    numero: string;
    cabecalho?: ReactNode;
    children: ReactNode;
    rodape?: ReactNode;
    rotulo?: string;
}

/** Só para pedido ou fila (docs/design.md, 5.1). */
export function Comanda({ numero, cabecalho, children, rodape, rotulo }: ComandaProps) {
    return (
        <section aria-label={rotulo ?? numero} className="comanda flex flex-col gap-3">
            <header className="flex flex-col gap-1">
                <h2 className="placa text-placa">{numero}</h2>
                {cabecalho}
            </header>
            <div className="comanda-picote" />
            <div className="flex flex-1 flex-col gap-2">{children}</div>
            {rodape && (
                <>
                    <div className="comanda-picote" />
                    {rodape}
                </>
            )}
        </section>
    );
}

export function Carregando({ texto = 'Carregando' }: { texto?: string }) {
    return (
        <p role="status" aria-live="polite" className="text-chapa-suave">
            {texto}…
        </p>
    );
}

/** Link para quem usa teclado pular o menu e o trilho. */
export function PularParaConteudo() {
    return (
        <a
            href="#conteudo"
            className="sr-only z-20 bg-papel px-4 py-3 font-bold focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
        >
            Pular para o conteúdo
        </a>
    );
}

export function Vazio({ titulo, children }: { titulo: string; children?: ReactNode }) {
    return (
        <div className="flex max-w-[70ch] flex-col gap-2 py-6">
            <p className="text-produto font-bold">{titulo}</p>
            {children && <div className="text-chapa-suave">{children}</div>}
        </div>
    );
}

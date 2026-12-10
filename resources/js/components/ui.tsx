import { Link } from '@inertiajs/react';
import { animate, useReducedMotion } from 'motion/react';
import {
    Fragment,
    useEffect,
    useId,
    useRef,
    type ButtonHTMLAttributes,
    type ChangeEventHandler,
    type InputHTMLAttributes,
    type ReactNode,
    type Ref,
} from 'react';

import { mascarar, reais, type Mascara } from '@/formatos';
import { duracao } from '@/tema';

type Variante = 'principal' | 'secundario' | 'destrutivo' | 'confirmar-destrutivo';

const VARIANTES: Record<Variante, string> = {
    // Um botão principal por tela (docs/design.md, 2). Desativado, guarda a borda mostarda para continuar
    // reconhecível, com o texto legível sobre o fundo.
    principal: 'bg-mostarda text-sobre-mostarda border-[1.5px] border-mostarda enabled:hover:brightness-95',
    secundario: 'bg-papel text-chapa border-[1.5px] border-chapa enabled:hover:bg-balcao disabled:border-linha',
    destrutivo: 'bg-papel text-ketchup border-[1.5px] border-ketchup enabled:hover:bg-balcao disabled:border-linha',
    // Fundo ketchup só no botão que confirma a ação destrutiva (docs/design.md, 7).
    'confirmar-destrutivo':
        'bg-ketchup text-sobre-ketchup border-[1.5px] border-ketchup enabled:hover:brightness-95 disabled:border-linha',
};

/** Classes do botão, para links e itens que precisam parecer botão sem ser `<button>`. */
export function classesDeBotao(variante: Variante = 'secundario') {
    return `pressiona inline-flex min-h-11 items-center justify-center gap-2 rounded-ui px-4 text-produto font-bold ${VARIANTES[variante]} disabled:cursor-not-allowed disabled:bg-balcao disabled:text-chapa-suave disabled:brightness-100`;
}

interface BotaoProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    variante?: Variante;
    atalho?: string;
}

export function Botao({ variante = 'secundario', atalho, className = '', children, ...resto }: BotaoProps) {
    return (
        <button
            type="button"
            data-variante={variante}
            className={`${classesDeBotao(variante)} ${className}`}
            {...resto}
        >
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
    /** Formato enquanto digita; o servidor guarda só os números. */
    mascara?: Mascara;
}

/** Leva o foco ao primeiro campo com erro quando chegam erros novos (docs/design.md, 14). */
export function FocoNoPrimeiroErro({ erros }: { erros: Record<string, string> }) {
    useEffect(() => {
        if (Object.keys(erros).length > 0) document.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [erros]);
    return null;
}

const DA_MASCARA: Record<Mascara, InputHTMLAttributes<HTMLInputElement>> = {
    telefone: { type: 'tel', inputMode: 'tel', maxLength: 15, placeholder: 'DDD e número' },
    cep: { inputMode: 'numeric', maxLength: 9, placeholder: '00000-000' },
    documento: { inputMode: 'numeric', maxLength: 18 },
};

/** Aplica a máscara no próprio campo e devolve o cursor para depois do mesmo dígito. */
function aoDigitar(
    mascara: Mascara,
    onChange?: ChangeEventHandler<HTMLInputElement>,
): ChangeEventHandler<HTMLInputElement> {
    return (evento) => {
        const campo = evento.target;
        const antes = campo.value;
        const novo = mascarar(mascara, antes);
        if (novo !== antes) {
            const digitos = antes.slice(0, campo.selectionStart ?? antes.length).replace(/\D/g, '').length;
            let cursor = 0;
            for (let vistos = 0; cursor < novo.length && vistos < digitos; cursor++) {
                if (/\d/.test(novo[cursor])) vistos++;
            }
            campo.value = novo;
            campo.setSelectionRange(cursor, cursor);
        }
        onChange?.(evento);
    };
}

export function Campo({ rotulo, ajuda, erro, mascara, className = '', ...resto }: CampoProps) {
    const id = useId();
    const descricao = erro || ajuda ? `${id}-descricao` : undefined;
    if (mascara) {
        const { value, defaultValue, onChange } = resto;
        resto = {
            ...DA_MASCARA[mascara],
            ...resto,
            value: typeof value === 'string' ? mascarar(mascara, value) : value,
            defaultValue: typeof defaultValue === 'string' ? mascarar(mascara, defaultValue) : defaultValue,
            onChange: aoDigitar(mascara, onChange),
        };
    }

    return (
        <div className={`flex flex-col gap-1 ${className}`}>
            <label htmlFor={id} className="font-semibold">
                {rotulo}
            </label>
            <input
                id={id}
                aria-invalid={erro ? true : undefined}
                aria-describedby={descricao}
                className={`min-h-11 rounded-ui border-[1.5px] bg-papel px-3 text-corpo text-chapa transition-[border-color,background-color] duration-(--duracao-toque) ease-toque placeholder:text-chapa-suave hover:border-chapa focus-visible:border-azulejo disabled:bg-balcao disabled:text-chapa-suave ${erro ? 'border-ketchup' : 'border-chapa-suave'}`}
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
    andamento: { texto: 'Em andamento', classe: 'border-mostarda bg-mostarda text-sobre-mostarda' },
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

/** Lugar do que ainda carrega, com a forma do conteúdo (docs/design.md, 14). Pulsa só na opacidade. */
export function Esqueleto({ linhas = 3, rotulo = 'Carregando' }: { linhas?: number; rotulo?: string }) {
    return (
        <div role="status" aria-label={rotulo} className="flex flex-col gap-3">
            {Array.from({ length: linhas }, (_, indice) => (
                <div
                    key={indice}
                    className="h-5 animate-esqueleto rounded-ui bg-linha"
                    style={{ width: `${90 - indice * 18}%` }}
                />
            ))}
        </div>
    );
}

interface Trecho {
    rotulo: string;
    href?: string;
}

/** Cabeçalho de toda página da retaguarda: caminho, título e a ação principal (docs/design.md, 12.1). */
export function CabecalhoPagina({
    titulo,
    caminho = [],
    apoio,
    acao,
}: {
    titulo: string;
    caminho?: Trecho[];
    /** Linha curta sob o título, como o nome da loja ativa. */
    apoio?: string;
    acao?: ReactNode;
}) {
    return (
        <header className="flex flex-wrap items-end justify-between gap-4">
            <div className="flex min-w-0 flex-col gap-1">
                {caminho.length > 0 && (
                    <nav aria-label="Caminho">
                        <ol className="flex flex-wrap gap-2 text-apoio text-chapa-suave">
                            {caminho.map((trecho, posicao) => (
                                <Fragment key={trecho.rotulo}>
                                    <li>
                                        {trecho.href ? (
                                            <Link
                                                href={trecho.href}
                                                className="underline underline-offset-4 hover:text-chapa"
                                            >
                                                {trecho.rotulo}
                                            </Link>
                                        ) : (
                                            trecho.rotulo
                                        )}
                                    </li>
                                    {posicao < caminho.length - 1 && <li aria-hidden="true">/</li>}
                                </Fragment>
                            ))}
                        </ol>
                    </nav>
                )}
                <h1 className="placa text-placa">{titulo}</h1>
                {apoio && <p className="text-chapa-suave">{apoio}</p>}
            </div>
            {acao}
        </header>
    );
}

function formatar(numero: number, formato: 'inteiro' | 'dinheiro') {
    return formato === 'dinheiro' ? reais(Math.round(numero)) : String(Math.round(numero));
}

/**
 * Número que passa do valor anterior ao novo (docs/design.md, 15). Com `dinheiro`, `valor` está em
 * centavos. `subirUmaVez` faz a contagem a partir de zero só na primeira vez da sessão.
 */
export function NumeroAnimado({
    valor,
    formato = 'inteiro',
    subirUmaVez,
}: {
    valor: number;
    formato?: 'inteiro' | 'dinheiro';
    subirUmaVez?: string;
}) {
    const elemento = useRef<HTMLSpanElement>(null);
    const anterior = useRef<number | null>(null);
    const reduzir = useReducedMotion();

    useEffect(() => {
        let inicio = anterior.current;
        anterior.current = valor;
        if (inicio === null && subirUmaVez && !sessionStorage.getItem(subirUmaVez)) {
            sessionStorage.setItem(subirUmaVez, 'sim');
            inicio = 0;
        }
        if (inicio === null || inicio === valor || reduzir) return;
        const controle = animate(inicio, valor, {
            duration: duracao('--duracao-tela') / 1000,
            ease: [0.2, 0, 0, 1],
            onUpdate: (atual) => {
                if (elemento.current) elemento.current.textContent = formatar(atual, formato);
            },
        });
        return () => controle.stop();
    }, [valor, reduzir, subirUmaVez, formato]);

    return (
        <span ref={elemento} className="numeros">
            {formatar(valor, formato)}
        </span>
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

/** Vazio diz o que falta e, se o perfil puder, traz o botão do próximo passo (docs/design.md, 8). */
export function Vazio({ titulo, children, acao }: { titulo: string; children?: ReactNode; acao?: ReactNode }) {
    return (
        <div className="flex max-w-[70ch] flex-col items-start gap-2 py-6">
            <p className="text-produto font-bold">{titulo}</p>
            {children && <div className="text-chapa-suave">{children}</div>}
            {acao && <div className="pt-2">{acao}</div>}
        </div>
    );
}

// Peças da estrutura do aplicativo (docs/design.md, 12): menu, gaveta, loja, conexão, tema e pessoa.
// As duas molduras (layouts/Retaguarda e layouts/Operacao) montam a tela só com estas peças.

import { Link, router, usePage } from '@inertiajs/react';
import * as Dialog from '@radix-ui/react-dialog';
import * as Menu from '@radix-ui/react-dropdown-menu';
import * as Dica from '@radix-ui/react-tooltip';
import {
    Armchair,
    Check,
    ChefHat,
    CreditCard,
    ClipboardList,
    Contact,
    Landmark,
    ChevronDown,
    ChartColumn,
    ChartLine,
    LayoutDashboard,
    Inbox,
    LogOut,
    MessageCircle,
    Monitor,
    Moon,
    Package,
    PackagePlus,
    Wheat,
    Printer,
    ReceiptText,
    QrCode,
    Receipt,
    Settings,
    ShieldCheck,
    KeyRound,
    ShoppingBasket,
    Sun,
    Tags,
    TrendingUp,
    Truck,
    Tv,
    Users,
    Wallet,
    Wifi,
    WifiOff,
    X,
    type LucideIcon,
} from 'lucide-react';
import { motion } from 'motion/react';
import { useEffect, useState, useSyncExternalStore, type KeyboardEvent, type ReactNode } from 'react';

import { Confirmacao } from '@/components/retorno';
import { useMudouDeConexao, useOnline } from '@/conexao';
import { usePendentes } from '@/fila';
import { esquecerPaginasGuardadas } from '@/pwa';
import { useTema, type Tema } from '@/tema';
import type { Permissao } from '@/types/inertia';

type Grupo = 'Operação' | 'Pedidos' | 'Cardápio' | 'Estoque' | 'Financeiro' | 'Relatórios' | 'Configurações';

interface Item {
    href: string;
    rotulo: string;
    icone: LucideIcon;
    grupo?: Grupo;
    /** Permissão que mostra o item; sem ela, todos veem. O servidor confere de novo na rota. */
    permissao?: Permissao;
    /** Módulo da loja que precisa estar ligado para o item aparecer. */
    modulo?: string;
}

const GRUPOS: Grupo[] = ['Operação', 'Pedidos', 'Cardápio', 'Estoque', 'Financeiro', 'Relatórios', 'Configurações'];

// Só telas que existem (sem link morto). Cada tela nova entra aqui, no grupo dela.
const ITENS: Item[] = [
    { href: '/', rotulo: 'Painel', icone: LayoutDashboard },
    {
        href: '/pdv',
        rotulo: 'PDV',
        icone: ShoppingBasket,
        grupo: 'Operação',
        permissao: 'vendas_criar',
    },
    {
        href: '/caixa',
        rotulo: 'Caixa',
        icone: Landmark,
        grupo: 'Operação',
        permissao: 'caixa_operar',
    },
    {
        href: '/vendas',
        rotulo: 'Vendas',
        icone: Receipt,
        grupo: 'Operação',
        permissao: 'vendas_criar',
    },
    {
        href: '/cozinha',
        rotulo: 'Cozinha',
        icone: ChefHat,
        grupo: 'Pedidos',
        permissao: 'vendas_criar',
    },
    {
        href: '/senhas',
        rotulo: 'Painel de senha',
        icone: Tv,
        grupo: 'Pedidos',
        permissao: 'vendas_criar',
    },
    {
        href: '/whatsapp/mensagens',
        rotulo: 'Mensagens',
        icone: Inbox,
        grupo: 'Pedidos',
        permissao: 'vendas_criar',
        modulo: 'whatsapp',
    },
    {
        href: '/mesas',
        rotulo: 'Mesas',
        icone: Armchair,
        grupo: 'Operação',
        permissao: 'vendas_criar',
        modulo: 'mesa',
    },
    {
        href: '/entregas',
        rotulo: 'Entregas',
        icone: Truck,
        grupo: 'Pedidos',
        permissao: 'vendas_criar',
    },
    {
        href: '/impressoes',
        rotulo: 'Impressões',
        icone: ReceiptText,
        grupo: 'Pedidos',
        permissao: 'reimprimir',
    },
    {
        href: '/clientes',
        rotulo: 'Clientes',
        icone: Contact,
        grupo: 'Operação',
        permissao: 'vendas_criar',
    },
    {
        href: '/produtos',
        rotulo: 'Produtos',
        icone: Package,
        grupo: 'Cardápio',
        permissao: 'produtos_ver',
    },
    {
        href: '/entrega',
        rotulo: 'Entrega',
        icone: Truck,
        grupo: 'Configurações',
        permissao: 'vendedores_gerenciar',
    },
    {
        href: '/whatsapp',
        rotulo: 'WhatsApp',
        icone: MessageCircle,
        grupo: 'Configurações',
        permissao: 'configuracao',
        modulo: 'whatsapp',
    },
    {
        href: '/cardapio-digital',
        rotulo: 'Cardápio digital',
        icone: QrCode,
        grupo: 'Cardápio',
        permissao: 'produtos_editar',
    },
    {
        href: '/categorias',
        rotulo: 'Categorias',
        icone: Tags,
        grupo: 'Cardápio',
        permissao: 'produtos_ver',
    },
    {
        href: '/insumos',
        rotulo: 'Insumos',
        icone: Wheat,
        grupo: 'Estoque',
        permissao: 'estoque_ver',
    },
    {
        href: '/fornecedores',
        rotulo: 'Fornecedores',
        icone: Truck,
        grupo: 'Estoque',
        permissao: 'estoque_editar',
    },
    {
        href: '/compras',
        rotulo: 'Compras',
        icone: PackagePlus,
        grupo: 'Estoque',
        permissao: 'estoque_editar',
    },
    {
        href: '/inventarios',
        rotulo: 'Inventário',
        icone: ClipboardList,
        grupo: 'Estoque',
        permissao: 'estoque_ver',
    },
    {
        href: '/contas',
        rotulo: 'Contas',
        icone: Wallet,
        grupo: 'Financeiro',
        permissao: 'financeiro_ver',
    },
    {
        href: '/fluxo-de-caixa',
        rotulo: 'Fluxo de caixa',
        icone: ChartLine,
        grupo: 'Financeiro',
        permissao: 'financeiro_ver',
    },
    {
        href: '/relatorios/tendencias',
        rotulo: 'Tendências',
        icone: TrendingUp,
        grupo: 'Relatórios',
        permissao: 'relatorios_ver',
    },
    {
        href: '/relatorios/vendas',
        rotulo: 'Vendas por canal',
        icone: ChartColumn,
        grupo: 'Relatórios',
        permissao: 'relatorios_ver',
    },
    {
        href: '/relatorios/caixa',
        rotulo: 'Fechamentos de caixa',
        icone: Landmark,
        grupo: 'Relatórios',
        permissao: 'relatorios_ver',
    },
    {
        href: '/usuarios',
        rotulo: 'Pessoas',
        icone: Users,
        grupo: 'Configurações',
        permissao: 'vendedores_gerenciar',
    },
    {
        href: '/perfis',
        rotulo: 'Perfis',
        icone: ShieldCheck,
        grupo: 'Configurações',
        permissao: 'usuarios_gerenciar',
    },
    {
        href: '/seguranca',
        rotulo: 'Segurança',
        icone: KeyRound,
        grupo: 'Configurações',
        permissao: 'usuarios_gerenciar',
    },
    {
        href: '/impressoras',
        rotulo: 'Impressoras',
        icone: Printer,
        grupo: 'Configurações',
        permissao: 'impressoras',
    },
    {
        href: '/pix',
        rotulo: 'Pix',
        icone: QrCode,
        grupo: 'Configurações',
    },
    {
        href: '/assinatura',
        rotulo: 'Assinatura',
        icone: CreditCard,
        grupo: 'Configurações',
        permissao: 'assinatura',
    },
    {
        href: '/configuracoes',
        rotulo: 'Configurações',
        icone: Settings,
        grupo: 'Configurações',
        permissao: 'configuracao',
    },
];

/** Itens que a pessoa pode abrir na loja ativa. */
export function useItensVisiveis(): Item[] {
    const { permissoes, modulos } = usePage().props.auth;
    return ITENS.filter(
        (item) => (!item.permissao || permissoes.includes(item.permissao)) && (!item.modulo || modulos?.[item.modulo]),
    );
}

/** Pode abrir a tela deste endereço? Para mostrar o botão do próximo passo só a quem pode. */
export function usePodeAbrir(href: string): boolean {
    return useItensVisiveis().some((item) => item.href === href);
}

const TELA_LARGA = '(min-width: 64rem)';

/** Tela de computador (menu lateral) ou estreita (gaveta). */
export function useTelaLarga(): boolean {
    return useSyncExternalStore(
        (avisar) => {
            const consulta = matchMedia(TELA_LARGA);
            consulta.addEventListener('change', avisar);
            return () => consulta.removeEventListener('change', avisar);
        },
        () => matchMedia(TELA_LARGA).matches,
        () => true,
    );
}

function caminhoAtual(url: string) {
    return url.split('?')[0];
}

function LinkDoMenu({
    item,
    ativo,
    recolhido,
    onde,
}: {
    item: Item;
    ativo: boolean;
    recolhido: boolean;
    onde: string;
}) {
    const Icone = item.icone;
    const link = (
        <Link
            href={item.href}
            aria-current={ativo ? 'page' : undefined}
            aria-label={recolhido ? item.rotulo : undefined}
            className="pressiona relative flex min-h-12 items-center gap-3 rounded-ui px-3 font-semibold text-chapa-suave hover:bg-balcao hover:text-chapa aria-[current=page]:bg-balcao aria-[current=page]:font-bold aria-[current=page]:text-chapa"
        >
            {ativo && (
                <motion.span
                    layoutId={`item-ativo-${onde}`}
                    transition={{ duration: 0.2, ease: [0.2, 0, 0, 1] }}
                    className="absolute inset-y-2 left-0 w-1 rounded-ui bg-mostarda"
                />
            )}
            <Icone aria-hidden className="size-5 shrink-0" />
            <span className={recolhido ? 'sr-only' : 'truncate'}>{item.rotulo}</span>
        </Link>
    );

    if (!recolhido) return link;
    return (
        <Dica.Root>
            <Dica.Trigger asChild>{link}</Dica.Trigger>
            <Dica.Portal>
                <Dica.Content
                    side="right"
                    sideOffset={8}
                    className="z-50 rounded-ui bg-trilho px-3 py-2 text-apoio font-semibold text-trilho-texto data-[state=closed]:animate-sai data-[state=delayed-open]:animate-entra"
                >
                    {item.rotulo}
                </Dica.Content>
            </Dica.Portal>
        </Dica.Root>
    );
}

const GRUPOS_GUARDADOS = 'lancheiro:menu-aberto';

// Só o grupo da tela atual (e Operação, o mais usado) abre sozinho; o que a pessoa abriu ou fechou
// fica guardado no aparelho.
function grupoAbertoGuardado(grupo: Grupo): boolean | undefined {
    if (typeof localStorage === 'undefined') return undefined;
    const guardados = JSON.parse(localStorage.getItem(GRUPOS_GUARDADOS) ?? '{}') as Record<string, boolean>;
    return guardados[grupo];
}

function guardarGrupoAberto(grupo: Grupo, aberto: boolean) {
    const guardados = JSON.parse(localStorage.getItem(GRUPOS_GUARDADOS) ?? '{}') as Record<string, boolean>;
    localStorage.setItem(GRUPOS_GUARDADOS, JSON.stringify({ ...guardados, [grupo]: aberto }));
}

function GrupoDoMenu({
    grupo,
    local,
    temAtual,
    children,
}: {
    grupo: Grupo;
    local: string;
    temAtual: boolean;
    children: ReactNode;
}) {
    const [aberto, setAberto] = useState(() => temAtual || (grupoAbertoGuardado(grupo) ?? grupo === 'Operação'));
    const id = `grupo-${local}-${semAcento(grupo)}`;

    useEffect(() => {
        if (temAtual) setAberto(true);
    }, [temAtual]);

    const alternar = () => {
        guardarGrupoAberto(grupo, !aberto);
        setAberto(!aberto);
    };

    return (
        <li className="flex flex-col">
            <button
                type="button"
                aria-expanded={aberto}
                aria-controls={id}
                onClick={alternar}
                className="flex min-h-11 items-center justify-between rounded-ui px-3 text-apoio font-bold text-chapa-suave hover:text-chapa"
            >
                {grupo}
                <ChevronDown
                    aria-hidden
                    className={`size-4 transition-transform duration-(--duracao-entra) ease-toque ${aberto ? '' : '-rotate-90'}`}
                />
            </button>
            <ul
                id={id}
                hidden={!aberto}
                className="flex flex-col gap-1 data-[aberto]:animate-entra"
                data-aberto={aberto || undefined}
            >
                {children}
            </ul>
        </li>
    );
}

function semAcento(texto: string) {
    return texto.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
}

/** O menu principal, igual no menu lateral e na gaveta. */
export function Navegacao({ recolhido = false, local }: { recolhido?: boolean; local: 'lateral' | 'gaveta' }) {
    const atual = caminhoAtual(usePage().url);
    const itens = useItensVisiveis();
    const soltos = itens.filter((item) => !item.grupo);

    const linha = (item: Item) => (
        <li key={item.href}>
            <LinkDoMenu item={item} ativo={atual === item.href} recolhido={recolhido} onde={local} />
        </li>
    );

    return (
        <Dica.Provider delayDuration={300}>
            <nav aria-label="Menu principal" className="px-2 py-3">
                <ul className="flex flex-col gap-1">
                    {soltos.map(linha)}
                    {GRUPOS.map((grupo) => {
                        const doGrupo = itens.filter((item) => item.grupo === grupo);
                        if (doGrupo.length === 0) return null;
                        if (recolhido) {
                            return (
                                <li key={grupo} className="border-t border-linha pt-1">
                                    <ul className="flex flex-col gap-1">{doGrupo.map(linha)}</ul>
                                </li>
                            );
                        }
                        return (
                            <GrupoDoMenu
                                key={grupo}
                                grupo={grupo}
                                local={local}
                                temAtual={doGrupo.some((item) => item.href === atual)}
                            >
                                {doGrupo.map(linha)}
                            </GrupoDoMenu>
                        );
                    })}
                </ul>
            </nav>
        </Dica.Provider>
    );
}

/** Encerra a sessão e apaga a cópia do PDV guardada no aparelho. Os avisos fechados voltam no próximo login. */
function sair() {
    void esquecerPaginasGuardadas();
    sessionStorage.removeItem('comunicados-fechados');
    router.post('/logout');
}

function vendasASincronizar(quantidade: number) {
    return quantidade === 1 ? '1 venda a sincronizar' : `${quantidade} vendas a sincronizar`;
}

/** Sair, com confirmação quando ainda há venda guardada só neste aparelho. */
function useSair() {
    const pendentes = usePendentes();
    const [confirmando, setConfirmando] = useState(false);

    const pedir = () => (pendentes > 0 ? setConfirmando(true) : sair());
    const dialogo = (
        <Confirmacao
            aberta={confirmando}
            aoMudar={setConfirmando}
            titulo="Sair com vendas a sincronizar?"
            confirmar="Sair mesmo assim"
            cancelar="Continuar conectado"
            aoConfirmar={sair}
        >
            <p>
                Ainda há {vendasASincronizar(pendentes)} neste aparelho. Se sair agora, elas só serão enviadas quando
                alguém desta loja entrar de novo neste aparelho.
            </p>
        </Confirmacao>
    );

    return { pedir, dialogo };
}

const TEMAS: { valor: Tema; rotulo: string; icone: LucideIcon }[] = [
    { valor: 'claro', rotulo: 'Claro', icone: Sun },
    { valor: 'escuro', rotulo: 'Escuro', icone: Moon },
    { valor: 'sistema', rotulo: 'Seguir o sistema', icone: Monitor },
];

/** Claro, escuro ou seguir o sistema; o indicador desliza até a escolha (docs/design.md, 15). */
export function EscolhaDeTema({ local }: { local: string }) {
    const pessoa = usePage().props.auth.usuario?.id;
    const [tema, escolher] = useTema(pessoa);

    const teclar = (evento: KeyboardEvent<HTMLDivElement>) => {
        const passo = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[evento.key];
        if (!passo) return;
        evento.preventDefault();
        const indice = TEMAS.findIndex((item) => item.valor === tema);
        const novo = TEMAS[(indice + passo + TEMAS.length) % TEMAS.length];
        escolher(novo.valor);
        evento.currentTarget.querySelector<HTMLElement>(`[data-tema="${novo.valor}"]`)?.focus();
    };

    return (
        <div
            role="radiogroup"
            aria-label="Tema"
            onKeyDown={teclar}
            className="inline-flex self-start rounded-ui border-[1.5px] border-linha bg-balcao p-0.5"
        >
            {TEMAS.map(({ valor, rotulo, icone: Icone }) => {
                const marcado = tema === valor;
                return (
                    <button
                        key={valor}
                        type="button"
                        role="radio"
                        aria-checked={marcado}
                        aria-label={rotulo}
                        title={rotulo}
                        data-tema={valor}
                        tabIndex={marcado ? 0 : -1}
                        onClick={() => escolher(valor)}
                        className="pressiona relative inline-flex size-10 items-center justify-center rounded-ui text-chapa-suave hover:text-chapa aria-checked:text-chapa"
                    >
                        {marcado && (
                            <motion.span
                                layoutId={`tema-${local}`}
                                transition={{ duration: 0.2, ease: [0.2, 0, 0, 1] }}
                                className="absolute inset-0 rounded-ui bg-papel ring-1 ring-linha"
                            />
                        )}
                        <Icone aria-hidden className="relative size-5" />
                    </button>
                );
            })}
        </div>
    );
}

/** Conexão e vendas ainda só neste aparelho, sempre à vista na barra. */
export function IndicadorConexao() {
    const online = useOnline();
    const pendentes = usePendentes();
    const pulsa = useMudouDeConexao(online);

    return (
        <div className="flex items-center gap-2" data-conexao={online ? 'online' : 'offline'}>
            <span
                key={online ? 'online' : 'offline'}
                className={`inline-flex min-h-9 items-center gap-2 rounded-ui px-3 text-apoio font-semibold ${pulsa ? 'animate-pulso' : ''} ${online ? 'text-alface' : 'bg-ketchup text-sobre-ketchup'}`}
            >
                {online ? <Wifi aria-hidden className="size-4" /> : <WifiOff aria-hidden className="size-4" />}
                <span className="max-md:sr-only">{online ? 'Online' : 'Sem internet'}</span>
            </span>
            {pendentes > 0 && (
                <span
                    data-pendentes={pendentes}
                    className="numeros inline-flex min-h-9 items-center rounded-ui bg-mostarda px-3 text-apoio font-semibold text-sobre-mostarda"
                >
                    {vendasASincronizar(pendentes)}
                </span>
            )}
        </div>
    );
}

const CONTEUDO_SUSPENSO =
    'z-50 min-w-56 origin-(--radix-dropdown-menu-content-transform-origin) rounded-ui bg-elevada p-1 text-chapa ring-1 ring-linha data-[state=closed]:animate-sai data-[state=open]:animate-entra';
const ITEM_SUSPENSO =
    'flex min-h-11 cursor-pointer items-center gap-3 rounded-ui px-3 font-semibold outline-none select-none data-highlighted:bg-balcao';

/** Loja ativa; com mais de uma loja, troca ali mesmo. */
export function SeletorDeLoja() {
    const { loja, lojas, logo } = usePage().props.auth;
    if (!loja) return null;
    const marca = logo && (
        <img src={logo} alt="" className="size-8 shrink-0 rounded-full object-cover ring-1 ring-linha" />
    );
    if (lojas.length < 2) {
        return (
            <p className="flex max-w-64 items-center gap-2 px-3 font-bold text-chapa">
                {marca}
                <span className="truncate">{loja.nome}</span>
            </p>
        );
    }

    return (
        <Menu.Root>
            <Menu.Trigger className="pressiona inline-flex min-h-11 max-w-72 items-center gap-2 rounded-ui px-3 font-bold text-chapa hover:bg-balcao data-[state=open]:bg-balcao">
                {marca}
                <span className="sr-only">Loja: </span>
                <span className="truncate">{loja.nome}</span>
                <ChevronDown aria-hidden className="size-4 shrink-0" />
            </Menu.Trigger>
            <Menu.Portal>
                <Menu.Content align="start" sideOffset={6} className={CONTEUDO_SUSPENSO}>
                    <Menu.Label className="px-3 py-2 text-apoio text-chapa-suave">Trocar de loja</Menu.Label>
                    <Menu.RadioGroup
                        value={String(loja.id)}
                        onValueChange={(id) => router.post('/lojas/ativa', { loja_id: Number(id) })}
                    >
                        {lojas.map((item) => (
                            <Menu.RadioItem key={item.id} value={String(item.id)} className={ITEM_SUSPENSO}>
                                <span className="flex size-4 items-center">
                                    <Menu.ItemIndicator>
                                        <Check aria-hidden className="size-4" />
                                    </Menu.ItemIndicator>
                                </span>
                                {item.nome}
                            </Menu.RadioItem>
                        ))}
                    </Menu.RadioGroup>
                </Menu.Content>
            </Menu.Portal>
        </Menu.Root>
    );
}

function iniciais(nome: string) {
    const partes = nome.trim().split(/\s+/);
    return (partes[0][0] + (partes.length > 1 ? partes[partes.length - 1][0] : '')).toUpperCase();
}

/** Nome, perfil nesta loja e Sair. */
export function MenuDaPessoa() {
    const { usuario, perfil } = usePage().props.auth;
    const { pedir, dialogo } = useSair();
    if (!usuario) return null;

    return (
        <>
            <Menu.Root>
                <Menu.Trigger className="pressiona inline-flex min-h-11 items-center gap-2 rounded-ui px-2 font-semibold text-chapa hover:bg-balcao data-[state=open]:bg-balcao">
                    <span
                        aria-hidden
                        className="inline-flex size-8 items-center justify-center rounded-full bg-chapa text-apoio font-bold text-papel"
                    >
                        {iniciais(usuario.nome)}
                    </span>
                    <span className="max-w-40 truncate max-md:sr-only">{usuario.nome}</span>
                    <ChevronDown aria-hidden className="size-4" />
                </Menu.Trigger>
                <Menu.Portal>
                    <Menu.Content align="end" sideOffset={6} className={CONTEUDO_SUSPENSO}>
                        <div className="flex flex-col px-3 py-2">
                            <p className="font-bold">{usuario.nome}</p>
                            <p className="text-apoio text-chapa-suave">{usuario.email}</p>
                            {perfil && <p className="pt-1 text-apoio">Perfil nesta loja: {perfil.nome}</p>}
                        </div>
                        <Menu.Separator className="my-1 h-px bg-linha" />
                        <Menu.Item className={ITEM_SUSPENSO} onSelect={pedir}>
                            <LogOut aria-hidden className="size-4" />
                            Sair
                        </Menu.Item>
                    </Menu.Content>
                </Menu.Portal>
            </Menu.Root>
            {dialogo}
        </>
    );
}

/** A navegação inteira como gaveta: no celular e nas telas de operação. */
export function Gaveta({ aberta, aoMudar }: { aberta: boolean; aoMudar: (aberta: boolean) => void }) {
    const { usuario, perfil } = usePage().props.auth;
    const { pedir, dialogo } = useSair();

    // Ao escolher um item, a página muda e a gaveta fecha.
    const url = usePage().url;
    const [ultima, setUltima] = useState(url);
    if (ultima !== url) {
        setUltima(url);
        if (aberta) aoMudar(false);
    }

    return (
        <>
            <Dialog.Root open={aberta} onOpenChange={aoMudar}>
                <Dialog.Portal>
                    <Dialog.Overlay className="fixed inset-0 z-40 bg-trilho/60 data-[state=closed]:animate-fundo-sai data-[state=open]:animate-fundo-entra" />
                    <Dialog.Content
                        id="gaveta"
                        aria-describedby={undefined}
                        // Sem Dialog.Trigger: o foco volta ao botão que abriu a gaveta.
                        onCloseAutoFocus={(evento) => {
                            evento.preventDefault();
                            document.querySelector<HTMLElement>('[aria-controls="gaveta"]')?.focus();
                        }}
                        className="fixed inset-y-0 left-0 z-50 flex w-[min(20rem,85vw)] flex-col overflow-y-auto overscroll-contain bg-elevada text-chapa ring-1 ring-linha data-[state=closed]:animate-gaveta-sai data-[state=open]:animate-gaveta-entra"
                    >
                        <div className="flex items-center justify-between border-b border-linha py-2 pr-2 pl-4">
                            <Dialog.Title translate="no" className="placa text-secao">
                                Lancheiro
                            </Dialog.Title>
                            <Dialog.Close className="pressiona inline-flex min-h-11 items-center gap-2 rounded-ui px-3 font-bold hover:bg-balcao">
                                <X aria-hidden className="size-5" />
                                Fechar
                            </Dialog.Close>
                        </div>
                        <div className="border-b border-linha px-2 py-2">
                            <SeletorDeLoja />
                        </div>
                        <Navegacao local="gaveta" />
                        <div className="mt-auto flex flex-col gap-3 border-t border-linha p-4">
                            <EscolhaDeTema local="gaveta" />
                            {usuario && (
                                <div>
                                    <p className="font-bold">{usuario.nome}</p>
                                    {perfil && (
                                        <p className="text-apoio text-chapa-suave">Perfil nesta loja: {perfil.nome}</p>
                                    )}
                                </div>
                            )}
                            <button
                                type="button"
                                onClick={pedir}
                                className="pressiona inline-flex min-h-11 items-center gap-2 self-start rounded-ui border-[1.5px] border-chapa px-4 font-bold hover:bg-balcao"
                            >
                                <LogOut aria-hidden className="size-4" />
                                Sair
                            </button>
                        </div>
                    </Dialog.Content>
                </Dialog.Portal>
            </Dialog.Root>
            {dialogo}
        </>
    );
}

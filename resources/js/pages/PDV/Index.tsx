import { abertaParaVender, type Abertura } from '@/abertura';
import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { MessageSquare, Minus, Plus, Search, X } from 'lucide-react';
import type { ChangeEvent, FormEvent } from 'react';
import { useEffect, useId, useMemo, useRef, useState } from 'react';

import { semAcento, useCatalogo, type Catalogo, type Produto } from '@/catalogo';
import { useTelaLarga } from '@/components/navegacao';
import { gruposDe, itensFixos, PainelDeOpcoes, type Escolha, type ItemMontado } from '@/components/painel-de-opcoes';
import {
    PainelDePagamento,
    somaDasPartes,
    trocoDasPartes,
    type AcoesDoPagamento,
    type DadosPix,
    type Forma,
    type Parte,
} from '@/components/painel-de-pagamento';
import { FalhasDeImpressao, type DocumentoComFalha } from '@/components/falhas-de-impressao';
import { avisar } from '@/components/retorno';
import { useOnline } from '@/conexao';
import { Botao, Campo, Carregando, Comanda, NumeroAnimado, Selo, Vazio } from '@/components/ui';
import { comandaDaCozinha, imprimirNoAgente, servidorResponde } from '@/impressao-local';
import { prefixoDoAparelho, proximaSequencia, registrarEvento, tokenCsrf, useLimiteSemInternet } from '@/fila';
import { dinheiro, quantidade, reais, telefone } from '@/formatos';
import { naOperacao } from '@/layouts/Operacao';
import { marcarVendaAberta } from '@/pwa';
import { achaCliente } from '@/pages/Clientes/Index';
import { centavos } from '@/pages/Produtos/Index';

export interface ItemDoPedido {
    chave: number;
    produto_id: number;
    nome: string;
    /** Preço de uma unidade com as opções pagas. */
    preco_centavos: number;
    quantidade: number;
    escolhas: Escolha[];
    observacao: string;
    inclui: string[];
}

let proximaChave = 1;

interface ItemConferido extends ItemDoPedido {
    indisponivel: boolean;
}

/**
 * O pedido aberto acompanha o catálogo mais novo do aparelho: preço e opções da versão atual (a venda
 * é conferida por ela) e o item que ficou indisponível marcado, sem sumir do pedido (H35 CA1).
 */
function conferirNoCatalogo(item: ItemDoPedido, catalogo: Catalogo): ItemConferido {
    const produto = catalogo.produtos.find((outro) => outro.id === item.produto_id);
    const opcoes = catalogo.grupos
        .filter((grupo) => grupo.produto_id === item.produto_id)
        .flatMap((grupo) => grupo.opcoes);
    const escolhas = item.escolhas.map((escolha) => {
        const opcao = opcoes.find((outra) => outra.id === escolha.opcao_id);
        return opcao ? { ...escolha, nome: opcao.nome, preco_centavos: opcao.preco_centavos } : null;
    });
    if (!produto || !produto.disponivel || escolhas.includes(null)) return { ...item, indisponivel: true };
    const validas = escolhas.filter((escolha) => escolha !== null);
    return {
        ...item,
        nome: produto.nome,
        escolhas: validas,
        preco_centavos: produto.preco_centavos + validas.reduce((soma, escolha) => soma + escolha.preco_centavos, 0),
        indisponivel: false,
    };
}

const BOTAO_DA_LINHA =
    'pressiona inline-flex size-11 shrink-0 items-center justify-center rounded-ui text-chapa-suave hover:bg-balcao hover:text-chapa disabled:opacity-40';

function LinhaDoPedido({
    item,
    aoMudarObservacao,
    aoMudarQuantidade,
    aoTirar,
}: {
    item: ItemConferido;
    aoMudarObservacao: (observacao: string) => void;
    aoMudarQuantidade: (quantidade: number) => void;
    aoTirar: () => void;
}) {
    const [anotando, setAnotando] = useState(false);
    return (
        <li className="flex flex-col gap-1">
            <div className="flex items-center gap-1">
                <span className="min-w-0 flex-1 font-semibold">{item.nome}</span>
                {item.indisponivel && <Selo estado="bloqueada">Indisponível</Selo>}
                <span className="numeros">{reais(item.preco_centavos * item.quantidade)}</span>
            </div>
            <div className="flex items-center gap-1">
                <button
                    type="button"
                    aria-label={`Uma unidade a menos de ${item.nome}`}
                    disabled={item.quantidade <= 1}
                    onClick={() => aoMudarQuantidade(item.quantidade - 1)}
                    className={BOTAO_DA_LINHA}
                >
                    <Minus aria-hidden className="size-4" />
                </button>
                <span className="numeros w-8 text-center font-semibold" aria-label={`Quantidade de ${item.nome}`}>
                    {item.quantidade}
                </span>
                <button
                    type="button"
                    aria-label={`Uma unidade a mais de ${item.nome}`}
                    disabled={item.quantidade >= 99}
                    onClick={() => aoMudarQuantidade(item.quantidade + 1)}
                    className={BOTAO_DA_LINHA}
                >
                    <Plus aria-hidden className="size-4" />
                </button>
                <span className="flex-1" />
                <button
                    type="button"
                    aria-label={`Observação de ${item.nome}`}
                    aria-expanded={anotando}
                    onClick={() => setAnotando((aberto) => !aberto)}
                    className={BOTAO_DA_LINHA}
                >
                    <MessageSquare aria-hidden className="size-4" />
                </button>
                <button type="button" aria-label={`Tirar ${item.nome}`} onClick={aoTirar} className={BOTAO_DA_LINHA}>
                    <X aria-hidden className="size-4" />
                </button>
            </div>
            <ul className="flex flex-col pl-2 text-chapa-suave">
                {item.inclui.length > 0 && <li>Inclui {item.inclui.join(', ')}</li>}
                {item.escolhas.map((escolha) => (
                    <li key={escolha.opcao_id} className="flex justify-between gap-2">
                        <span>
                            {escolha.preco_centavos > 0 ? '+ ' : ''}
                            {escolha.nome}
                        </span>
                        {escolha.preco_centavos > 0 && <span className="numeros">{reais(escolha.preco_centavos)}</span>}
                    </li>
                ))}
                {item.observacao && !anotando && <li>Obs.: {item.observacao}</li>}
            </ul>
            {anotando && (
                <input
                    aria-label={`Observação de ${item.nome}`}
                    value={item.observacao}
                    maxLength={140}
                    autoComplete="off"
                    // O campo abre por um toque do vendedor: o foco vai para onde ele vai digitar.
                    // eslint-disable-next-line jsx-a11y/no-autofocus
                    autoFocus
                    onChange={(evento) => aoMudarObservacao(evento.target.value)}
                    onKeyDown={(evento) => evento.key === 'Enter' && setAnotando(false)}
                    onBlur={() => setAnotando(false)}
                    placeholder="Ex.: sem cebola"
                    className="min-h-11 rounded-ui border-2 border-chapa-suave bg-papel px-3 focus-visible:border-azulejo"
                />
            )}
        </li>
    );
}

/** Produtos na ordem das categorias; a busca procura em todas, a categoria escolhida filtra a grade. */
function vitrine(catalogo: Catalogo, categoria: number | null, busca: string): Produto[] {
    const ordem = new Map(catalogo.categorias.map((cat) => [cat.id, cat.ordem]));
    const termo = semAcento(busca.trim());
    return catalogo.produtos
        .filter((produto) =>
            termo ? semAcento(produto.nome).includes(termo) : categoria === null || produto.categoria_id === categoria,
        )
        .sort(
            (a, b) =>
                (ordem.get(a.categoria_id) ?? 0) - (ordem.get(b.categoria_id) ?? 0) || a.nome.localeCompare(b.nome),
        );
}

function BotaoDoProduto({ produto, aoTocar }: { produto: Produto; aoTocar: () => void }) {
    return (
        <button
            type="button"
            onClick={aoTocar}
            disabled={!produto.disponivel}
            className="flex min-h-24 w-full flex-col items-start justify-between gap-2 rounded-ui border-2 border-linha bg-papel p-3 text-left transition-[border-color] duration-(--duracao-toque) ease-toque hover:border-chapa focus-visible:border-azulejo disabled:cursor-not-allowed disabled:opacity-60 disabled:hover:border-linha"
        >
            <span className="text-produto font-semibold">{produto.nome}</span>
            <span className="flex w-full flex-wrap items-center justify-between gap-2">
                <span className="numeros font-semibold">{reais(produto.preco_centavos)}</span>
                {!produto.disponivel && <Selo estado="bloqueada">Indisponível</Selo>}
            </span>
        </button>
    );
}

interface ClienteDoPdv {
    id: number;
    nome: string;
    telefone: string;
    /** Outros números do cliente, que a busca também acha (H170). */
    telefones_extras?: string[];
    enderecos: { id: number; bairro: string; resumo: string }[];
}

interface RegraDaEntrega {
    regra: 'fixa' | 'bairro' | 'distancia' | null;
    taxa_fixa_centavos: number;
    bairros: { bairro: string; valor_centavos: number }[];
}

/** Taxa pela regra da loja (C-014); `null` quando o operador precisa informar (distância ou bairro fora da tabela). */
function taxaDaRegra(entrega: RegraDaEntrega, bairro: string | undefined): number | null {
    if (entrega.regra === null) return 0;
    if (entrega.regra === 'fixa') return entrega.taxa_fixa_centavos;
    if (entrega.regra === 'bairro' && bairro !== undefined) {
        const procurado = semAcento(bairro.trim().toLowerCase());
        return (
            entrega.bairros.find((taxa) => semAcento(taxa.bairro.trim().toLowerCase()) === procurado)?.valor_centavos ??
            null
        );
    }
    return null;
}

type ComoRecebe = 'balcao' | 'entrega' | 'retirada';
const COMO_RECEBE: { valor: ComoRecebe; nome: string }[] = [
    { valor: 'balcao', nome: 'Balcão' },
    { valor: 'entrega', nome: 'Entrega' },
    { valor: 'retirada', nome: 'Retirada' },
];

interface Props {
    caixas_abertos: string[];
    pix: DadosPix | null;
    pode_cadastrar_pix: boolean;
    regra_de_estoque: 'avisar' | 'bloquear';
    /** Segredo do agente local; nulo sem agente pareado (H62). */
    agente_local: string | null;
    impressoes_com_falha: DocumentoComFalha[];
    clientes: ClienteDoPdv[];
    /** Loja com WhatsApp ligado: o operador marca o pedido que veio da conversa (H74 CA2). */
    whatsapp: boolean;
    entrega: RegraDaEntrega;
    /** `?whatsapp=ID`: pedido pendente do WhatsApp a conferir e lançar (H119). */
    pedido_whatsapp: PedidoDoWhatsApp | null;
    /** Regra de abertura: loja fechada não vende, nem sem internet. */
    abertura: Abertura | null;
}

interface PedidoDoWhatsApp {
    id: number;
    telefone: string;
    estado: 'pendente' | 'lancado';
    itens: { produto_id: number; quantidade: number }[];
    /** Número da venda que já lançou o pedido. */
    venda: string | null;
    cliente_id: number | null;
}

/** Telefone como o servidor guarda: só DDD e número, sem o 55. */
function digitosDoTelefone(texto: string): string {
    const digitos = texto.replace(/\D/g, '');
    return digitos.length >= 12 && digitos.startsWith('55') ? digitos.slice(2) : digitos;
}

/**
 * Cliente novo sem sair do PDV (H116): nome, telefone e, na entrega, o endereço. Salvo, o cliente
 * (e o endereço) ficam escolhidos no pedido, que continua montado. Pede internet.
 */
function NovoCliente({
    entrega,
    aoSalvar,
    aoFechar,
}: {
    entrega: boolean;
    aoSalvar: (cliente: ClienteDoPdv) => void;
    aoFechar: () => void;
}) {
    const online = useOnline();
    const formulario = useForm({
        nome: '',
        telefone: '',
        logradouro: '',
        numero: '',
        bairro: '',
        cidade: '',
        referencia: '',
    });
    const erros = formulario.errors as Record<string, string>;
    const campo = (nome: keyof typeof formulario.data) => ({
        value: formulario.data[nome],
        onChange: (evento: ChangeEvent<HTMLInputElement>) => formulario.setData(nome, evento.target.value),
        autoComplete: 'off',
    });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            nome: dados.nome,
            telefone: dados.telefone,
            endereco: entrega
                ? {
                      logradouro: dados.logradouro,
                      numero: dados.numero,
                      bairro: dados.bairro,
                      cidade: dados.cidade,
                      referencia: dados.referencia,
                  }
                : null,
        }));
        formulario.post('/clientes', {
            preserveScroll: true,
            preserveState: true,
            onSuccess: (pagina) => {
                // O mais novo com este telefone: o número não é único entre clientes.
                const telefone = digitosDoTelefone(formulario.data.telefone);
                const novo = (pagina.props.clientes as ClienteDoPdv[])
                    .filter((outro) => outro.telefone === telefone)
                    .sort((a, b) => b.id - a.id)[0];
                if (novo) aoSalvar(novo);
            },
        });
    };
    return (
        <form onSubmit={salvar} aria-label="Novo cliente" className="flex flex-col gap-3 rounded-ui bg-balcao p-3">
            <Campo rotulo="Nome do cliente" required maxLength={120} erro={erros.nome} {...campo('nome')} />
            <Campo
                rotulo="Telefone do cliente"
                required
                mascara="telefone"
                erro={erros.telefone}
                {...campo('telefone')}
            />
            {entrega && (
                <>
                    <Campo
                        rotulo="Rua ou avenida"
                        required
                        erro={erros['endereco.logradouro']}
                        {...campo('logradouro')}
                    />
                    <div className="flex gap-3">
                        <Campo
                            rotulo="Número"
                            required
                            className="w-28"
                            erro={erros['endereco.numero']}
                            {...campo('numero')}
                        />
                        <Campo
                            rotulo="Bairro"
                            required
                            className="flex-1"
                            erro={erros['endereco.bairro']}
                            {...campo('bairro')}
                        />
                    </div>
                    <Campo rotulo="Cidade" required erro={erros['endereco.cidade']} {...campo('cidade')} />
                    <Campo rotulo="Referência" erro={erros['endereco.referencia']} {...campo('referencia')} />
                </>
            )}
            {!online && <p className="text-apoio">Sem internet: o cadastro do cliente pede conexão.</p>}
            <div className="flex flex-wrap gap-2">
                <Botao type="submit" variante="principal" disabled={!online || formulario.processing}>
                    {formulario.processing ? 'Salvando…' : 'Salvar cliente'}
                </Botao>
                <Botao onClick={aoFechar}>Cancelar</Botao>
            </div>
        </form>
    );
}

/** Loja fechada: no modo manual, abre ali mesmo; no automático, diz onde mudar. */
function LojaFechada({ modo }: { modo: Abertura['modo'] }) {
    const online = useOnline();
    return (
        <div className="flex flex-col gap-2 rounded-ui bg-balcao p-3">
            <p role="alert" className="font-semibold text-ketchup">
                Loja fechada: não dá para vender agora.
            </p>
            {modo === 'manual' ? (
                <Botao
                    className="self-start"
                    disabled={!online}
                    onClick={() => router.post('/abertura', {}, { preserveScroll: true, preserveState: true })}
                >
                    {online ? 'Abrir a loja' : 'Abrir a loja pede internet'}
                </Botao>
            ) : (
                <p className="text-apoio text-chapa-suave">
                    A loja abre pelos horários. Para vender fora deles, escolha abertura manual em Configurações.
                </p>
            )}
        </div>
    );
}

/**
 * Caixa fechado: abre ali mesmo, com o valor inicial, e volta ao PDV com o pedido montado (H115).
 * Abrir o caixa pede internet; sem ela, o botão diz por quê.
 */
function AbrirCaixaAqui({ aparelho, temItens }: { aparelho: string; temItens: boolean }) {
    const online = useOnline();
    const formulario = useForm({ valor: '' });
    const erros = formulario.errors as Record<string, string>;
    const abrir = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({ aparelho, valor_inicial_centavos: centavos(dados.valor), do_pdv: true }));
        formulario.post('/caixas', { preserveScroll: true, preserveState: true });
    };
    return (
        <form onSubmit={abrir} aria-label="Abrir o caixa" className="flex flex-col gap-2 rounded-ui bg-balcao p-3">
            <p role={temItens ? 'alert' : 'status'} className="font-semibold text-ketchup">
                Abra o caixa deste aparelho para receber.
            </p>
            <div className="flex flex-wrap items-end gap-2">
                <label className="flex flex-col gap-1">
                    <span className="text-apoio font-semibold">Valor inicial (R$)</span>
                    <input
                        value={formulario.data.valor}
                        onChange={(evento) => formulario.setData('valor', evento.target.value)}
                        inputMode="decimal"
                        autoComplete="off"
                        placeholder="0,00"
                        required
                        aria-invalid={erros.valor_inicial_centavos ? true : undefined}
                        className="min-h-11 w-32 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3"
                    />
                </label>
                <Botao type="submit" disabled={!online || formulario.processing} className="min-h-11">
                    {formulario.processing ? 'Abrindo…' : 'Abrir caixa'}
                </Botao>
            </div>
            {!online && <p className="text-apoio">Sem internet: o caixa só abre com conexão.</p>}
            {(erros.valor_inicial_centavos ?? erros.aparelho) && (
                <p role="alert" className="text-apoio text-ketchup">
                    {erros.valor_inicial_centavos ?? erros.aparelho}
                </p>
            )}
        </form>
    );
}

export default function PDV({
    caixas_abertos,
    pix,
    pode_cadastrar_pix,
    impressoes_com_falha,
    clientes,
    regra_de_estoque,
    agente_local: agenteLocal,
    whatsapp,
    entrega,
    pedido_whatsapp: pedidoWhatsApp,
    abertura,
}: Props) {
    const campoDoCliente = useId();
    const campoDoEndereco = useId();
    // Cliente vinculado à venda (H49): opcional; volta a "Sem cliente" a cada pedido novo. A ficha do
    // cliente abre o PDV com ele escolhido (`?cliente=ID`, H107).
    const [cliente, setCliente] = useState(() => {
        const pedido = new URLSearchParams(window.location.search).get('cliente') ?? '';
        return clientes.some((outro) => String(outro.id) === pedido) ? pedido : '';
    });
    const [buscaDoCliente, setBuscaDoCliente] = useState('');
    const [cadastrando, setCadastrando] = useState(false);
    const clientesAchados = clientes.filter(
        (outro) => String(outro.id) === cliente || achaCliente(outro, buscaDoCliente),
    );
    // Entrega pede cliente e endereço antes de receber; retirada não pede (H69, RF-05 CA1).
    const [comoRecebe, setComoRecebe] = useState<ComoRecebe>('balcao');
    const [endereco, setEndereco] = useState('');
    const [peloWhatsapp, setPeloWhatsapp] = useState(false);
    const enderecosDoCliente = clientes.find((outro) => String(outro.id) === cliente)?.enderecos ?? [];
    const [taxaDigitada, setTaxaDigitada] = useState('');
    const bairroDaEntrega = enderecosDoCliente.find((outro) => String(outro.id) === endereco)?.bairro;
    const taxaCalculada = comoRecebe === 'entrega' && endereco ? taxaDaRegra(entrega, bairroDaEntrega) : 0;
    const taxa = taxaCalculada ?? centavos(taxaDigitada);
    const faltaEntrega = comoRecebe === 'entrega' && (!cliente || !endereco || taxa === null);
    const busca = useId();
    const larga = useTelaLarga();
    // No celular (H143), o rodapé é uma linha só até o operador ir receber.
    const [rodapeAberto, setRodapeAberto] = useState(false);
    const comanda = useRef<HTMLDivElement>(null);
    const { props } = usePage();
    const catalogo = useCatalogo(props.auth.loja?.id);
    const [termo, setTermo] = useState('');
    const [categoria, setCategoria] = useState<number | null>(null);
    const [itens, setItens] = useState<ItemDoPedido[]>([]);
    const conferidos = useMemo(
        () => itens.map((item) => (catalogo ? conferirNoCatalogo(item, catalogo) : { ...item, indisponivel: false })),
        [itens, catalogo],
    );
    const temIndisponivel = conferidos.some((item) => item.indisponivel);
    const total = conferidos.reduce((soma, item) => soma + item.preco_centavos * item.quantidade, 0);
    // O pagamento cobre os itens e a taxa da entrega (C-014).
    const aPagar = total + (taxa ?? 0);
    const quantos = itens.reduce((soma, item) => soma + item.quantidade, 0);

    const produtos = useMemo(() => (catalogo ? vitrine(catalogo, categoria, termo) : []), [catalogo, categoria, termo]);
    const categoriasComProduto = useMemo(
        () =>
            catalogo
                ? [...catalogo.categorias]
                      .sort((a, b) => a.ordem - b.ordem)
                      .filter((cat) => catalogo.produtos.some((produto) => produto.categoria_id === cat.id))
                : [],
        [catalogo],
    );

    const [montando, setMontando] = useState<Produto | null>(null);
    const campoDeBusca = useRef<HTMLInputElement>(null);
    const painel = useRef<AcoesDoPagamento>(null);
    // Troco da última venda fica à vista até o próximo item: o aviso rápido some em 5 s.
    const [ultimaVenda, setUltimaVenda] = useState<{ numero: string; troco: number } | null>(null);
    // Pedido cancelado guardado para desfazer o toque errado.
    // Pedido cancelado, inteiro, para "Desfazer o cancelamento" (H104 CA5).
    const [desfeito, setDesfeito] = useState<{
        itens: ItemDoPedido[];
        cliente: string;
        comoRecebe: ComoRecebe;
        endereco: string;
        taxaDigitada: string;
        peloWhatsapp: boolean;
        doWhatsApp: typeof doWhatsApp;
        aConferir: typeof aConferir;
    } | null>(null);
    const voltarABusca = () => {
        if (larga) campoDeBusca.current?.focus();
    };

    // Pagamento (H38): partes lançadas no painel; o pedido fica pendente até cobrir o total ou ser
    // cancelado (RF-10 CA4). Mudou o pedido, o pagamento recomeça.
    const [aparelho] = useState(prefixoDoAparelho);
    const caixaAberto = caixas_abertos.includes(aparelho);
    const [pagando, setPagando] = useState<Forma | null>(null);
    const [partes, setPartes] = useState<Parte[]>([]);
    const [recebido, setRecebido] = useState('');
    // O UUID da venda nasce antes do pagamento: o Pix leva o identificador dela (H101).
    const [venda, setVenda] = useState(() => crypto.randomUUID());
    useEffect(() => {
        setPartes([]);
        setPagando(null);
    }, [aPagar]);
    const falta = aPagar - somaDasPartes(partes);

    function colocar(montado: ItemMontado) {
        // O catálogo pode ter mudado com o painel aberto: produto que ficou indisponível não entra.
        if (!catalogo?.produtos.some((produto) => produto.id === montado.produto.id && produto.disponivel)) {
            avisar(`${montado.produto.nome} ficou indisponível e não entrou no pedido.`, 'erro');
            return;
        }
        setUltimaVenda(null);
        setDesfeito(null);
        setItens((atuais) => {
            // Mesmo produto sem opções nem observação soma na linha que já existe.
            const igual =
                montado.escolhas.length === 0 && !montado.observacao
                    ? atuais.find(
                          (item) =>
                              item.produto_id === montado.produto.id && item.escolhas.length === 0 && !item.observacao,
                      )
                    : undefined;
            return igual
                ? atuais.map((item) => (item === igual ? { ...item, quantidade: item.quantidade + 1 } : item))
                : [
                      ...atuais,
                      {
                          chave: proximaChave++,
                          produto_id: montado.produto.id,
                          nome: montado.produto.nome,
                          preco_centavos: montado.preco_centavos,
                          quantidade: 1,
                          escolhas: montado.escolhas,
                          observacao: montado.observacao,
                          inclui: montado.inclui,
                      },
                  ];
        });
    }

    const [confirmando, setConfirmando] = useState(false);
    // A conferência do estoque espera a rede: o PDV mostra na hora que está conferindo (RF-23 CA1).
    const [conferindo, setConferindo] = useState(false);
    // No limite sem sincronizar, novas vendas param até a fila subir (H60).
    const noLimite = useLimiteSemInternet().situacao === 'bloqueio';
    // Confere a abertura a cada 30 segundos: o horário vira com a tela parada.
    const [relogio, setRelogio] = useState(() => new Date());
    useEffect(() => {
        const intervalo = setInterval(() => setRelogio(new Date()), 30_000);
        return () => clearInterval(intervalo);
    }, []);
    const lojaAberta = abertaParaVender(abertura, relogio);
    const podeReceber =
        lojaAberta &&
        conferidos.length > 0 &&
        !temIndisponivel &&
        caixaAberto &&
        !confirmando &&
        !conferindo &&
        !noLimite &&
        !faltaEntrega;
    const [faltaEstoque, setFaltaEstoque] = useState<{ texto: string; bloqueia: boolean } | null>(null);
    useEffect(() => setFaltaEstoque(null), [itens]);
    // Venda aberta segura a troca de versão: recarregar a página perderia os itens lançados (H63).
    const aberta = itens.length > 0;
    useEffect(() => {
        marcarVendaAberta(aberta);
        return () => marcarVendaAberta(false);
    }, [aberta]);

    /**
     * Com internet, confere o estoque antes de receber (H58): a loja escolhe avisar ou bloquear.
     * Sem internet a venda segue (arquitetura 8.6). Erro do servidor só deixa seguir na regra avisar
     * (D-52). Devolve se pode receber.
     */
    async function conferirEstoque(): Promise<boolean> {
        if (!navigator.onLine) return true;
        setConferindo(true);
        try {
            const resposta = await fetch('/estoque/conferencia', {
                method: 'POST',
                credentials: 'same-origin',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-XSRF-TOKEN': tokenCsrf(),
                },
                body: JSON.stringify({
                    itens: conferidos.map((item) => ({
                        produto_id: item.produto_id,
                        quantidade: item.quantidade,
                        opcoes: item.escolhas.map((escolha) => escolha.opcao_id),
                    })),
                }),
            });
            if (!resposta.ok) {
                if (regra_de_estoque === 'avisar') return true;
                setFaltaEstoque({
                    texto: 'Não deu para conferir o estoque, e a loja não vende sem estoque. Recarregue a página e tente de novo.',
                    bloqueia: true,
                });
                return false;
            }
            const conferencia = (await resposta.json()) as {
                regra: 'avisar' | 'bloquear';
                faltas: { insumo: string; unidade: string; falta_milesimos: number }[];
            };
            if (conferencia.faltas.length === 0) {
                setFaltaEstoque(null);
                return true;
            }
            const lista = conferencia.faltas
                .map((falta) => `${falta.insumo} (faltam ${quantidade(falta.falta_milesimos, falta.unidade)})`)
                .join(', ');
            const bloqueia = conferencia.regra === 'bloquear';
            setFaltaEstoque({
                texto: bloqueia
                    ? `Estoque insuficiente: ${lista}. A loja não vende sem estoque; tire o item ou registre a compra.`
                    : `Estoque insuficiente: ${lista}. A venda segue e o saldo fica negativo.`,
                bloqueia,
            });
            return !bloqueia;
        } catch {
            return true;
        } finally {
            setConferindo(false);
        }
    }

    async function abrirPagamento(forma: Forma) {
        if (!podeReceber || (forma === 'pix' && !pix)) return;
        if (pagando === null && !(await conferirEstoque())) return;
        setMontando(null);
        setPagando(forma);
        if (forma === 'dinheiro') setRecebido(dinheiro(falta));
    }

    /**
     * F9: lança o valor do formulário aberto (dinheiro ou cartão) e conclui quando o pagamento cobre o
     * total. No Pix, é o "Confirmar recebimento".
     */
    function receber() {
        if (!podeReceber) return;
        if (pagando === null) return void abrirPagamento('dinheiro');
        if (pagando === 'pix') return pagarPix(true);
        const finais = falta > 0 ? painel.current?.lancar() : partes;
        if (!finais) return;
        if (somaDasPartes(finais) < aPagar) {
            setPartes(finais);
            setRecebido(dinheiro(aPagar - somaDasPartes(finais)));
            return;
        }
        void confirmar(finais);
    }

    /** Pix pela chave do que falta: confirmado agora ou deixado para o Caixa (H102). */
    function pagarPix(confirmado: boolean) {
        if (!podeReceber || falta <= 0) return;
        void confirmar([...partes, { forma: 'pix_chave', valor_centavos: falta, confirmado }]);
    }

    /** Esc volta um passo: do pagamento ou das opções para os produtos, e o foco volta à busca. */
    function voltar() {
        if (pagando === null && montando === null) return;
        setPagando(null);
        setMontando(null);
        voltarABusca();
    }

    const atalhos = useRef({ abrirPagamento, receber, voltar });
    atalhos.current = { abrirPagamento, receber, voltar };
    useEffect(() => {
        const teclar = (evento: KeyboardEvent) => {
            const acao = {
                F2: () => atalhos.current.abrirPagamento('dinheiro'),
                F3: () => atalhos.current.abrirPagamento('cartao'),
                F4: () => atalhos.current.abrirPagamento('pix'),
                F9: () => atalhos.current.receber(),
                Escape: () => atalhos.current.voltar(),
            }[evento.key];
            if (!acao) return;
            evento.preventDefault();
            void acao();
        };
        window.addEventListener('keydown', teclar);
        return () => window.removeEventListener('keydown', teclar);
    }, []);

    /** Grava a venda e o pagamento no aparelho primeiro e enfileira os dois eventos (H33 CA1, H38, D-07). */
    async function confirmar(pagas: Parte[]) {
        const loja = props.auth.loja?.id;
        const usuario = props.auth.usuario?.id;
        if (
            !catalogo ||
            conferidos.length === 0 ||
            temIndisponivel ||
            loja === undefined ||
            usuario === undefined ||
            confirmando ||
            noLimite
        )
            return;
        setConfirmando(true);
        try {
            // Sem servidor, a comanda vai direto ao agente deste computador; o UUID dela segue na venda
            // para o servidor não mandar outra igual quando a conexão voltar (H62, D-56).
            const comandaLocal = agenteLocal && !(await servidorResponde()) ? crypto.randomUUID() : null;
            const sequencia = proximaSequencia();
            const numero = `${aparelho}-${String(sequencia).padStart(4, '0')}`;
            await registrarEvento({
                id: venda,
                loja,
                usuario,
                tipo: 'venda_criada',
                aparelho,
                sequencia,
                estado: 'pendente',
                criado_em: new Date().toISOString(),
                dados: {
                    numero,
                    catalogo_versao: catalogo.versao,
                    total_centavos: total,
                    cliente_id: cliente ? Number(cliente) : null,
                    comanda_local: comandaLocal,
                    tipo_de_entrega: comoRecebe === 'balcao' ? null : comoRecebe,
                    endereco_id: comoRecebe === 'entrega' ? Number(endereco) : null,
                    taxa_entrega_centavos: comoRecebe === 'entrega' ? (taxa ?? 0) : 0,
                    pelo_whatsapp: peloWhatsapp,
                    pedido_whatsapp_id: doWhatsApp?.id ?? null,
                    itens: conferidos.map((item) => ({
                        produto_id: item.produto_id,
                        quantidade: item.quantidade,
                        preco_centavos: item.preco_centavos,
                        observacao: item.observacao,
                        opcoes: item.escolhas.map((escolha) => escolha.opcao_id),
                    })),
                },
            });
            // Sem partes, o cliente paga na entrega (acerto do entregador) ou na retirada (Caixa).
            if (pagas.length > 0)
                await registrarEvento({
                    id: crypto.randomUUID(),
                    loja,
                    usuario,
                    tipo: 'pagamento_registrado',
                    aparelho,
                    sequencia: proximaSequencia(),
                    estado: 'pendente',
                    criado_em: new Date().toISOString(),
                    dados: { venda, partes: pagas },
                });
            const troco = trocoDasPartes(pagas);
            const comanda =
                comandaLocal && agenteLocal
                    ? imprimirNoAgente(agenteLocal, {
                          id: comandaLocal,
                          tipo: 'comanda_cozinha',
                          conteudo: comandaDaCozinha(numero, conferidos),
                      })
                    : null;
            const pagaDepois = pagas.length === 0 ? comoRecebe : null;
            setVenda(crypto.randomUUID());
            limpar();
            setUltimaVenda({ numero, troco });
            voltarABusca();
            const aConfirmar = pagas.some((parte) => parte.forma === 'pix_chave' && !parte.confirmado);
            avisar(
                pagaDepois === 'entrega'
                    ? `Pedido ${numero} lançado. O entregador recebe e acerta em Entregas.`
                    : pagaDepois
                      ? `Pedido ${numero} lançado. O cliente paga no Caixa ao retirar.`
                      : aConfirmar
                        ? `Pedido ${numero} aguardando o Pix. Confirme na tela Caixa quando cair.`
                        : `Pedido ${numero} recebido.${troco > 0 ? ` Troco: ${reais(troco)}.` : ''}`,
            );
            void comanda?.then((impressa) =>
                impressa
                    ? avisar(`Sem servidor: comanda do pedido ${numero} impressa por este computador.`)
                    : avisar(
                          `A comanda do pedido ${numero} não imprimiu: o programa de impressão deste computador não respondeu. Ela sai quando a conexão voltar.`,
                          'erro',
                      ),
            );
        } catch {
            avisar('Não deu para gravar o pedido neste aparelho. Tente de novo.', 'erro');
        } finally {
            setConfirmando(false);
        }
    }

    // Pedido pendente do WhatsApp (H119): os itens entram pelo catálogo do aparelho para o operador
    // conferir; produto com opções fica para escolher, e o que saiu do catálogo aparece com o aviso.
    const [doWhatsApp, setDoWhatsApp] = useState(pedidoWhatsApp?.estado === 'pendente' ? pedidoWhatsApp : null);
    const [aConferir, setAConferir] = useState<{ produto: Produto | null; produto_id: number; quantidade: number }[]>(
        [],
    );
    const trouxeDoWhatsApp = useRef(false);
    useEffect(() => {
        if (!catalogo || !doWhatsApp || trouxeDoWhatsApp.current) return;
        trouxeDoWhatsApp.current = true;
        const sobra: typeof aConferir = [];
        for (const item of doWhatsApp.itens) {
            const produto = catalogo.produtos.find((outro) => outro.id === item.produto_id && outro.disponivel) ?? null;
            if (produto && gruposDe(catalogo, produto).length === 0) {
                for (let vez = 0; vez < item.quantidade; vez++) tocar(produto);
            } else {
                sobra.push({ produto, produto_id: item.produto_id, quantidade: item.quantidade });
            }
        }
        setAConferir(sobra);
        setPeloWhatsapp(true);
        if (clientes.some((outro) => outro.id === doWhatsApp.cliente_id)) setCliente(String(doWhatsApp.cliente_id));
        // Uma vez, quando o catálogo do aparelho chega.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [catalogo, doWhatsApp]);

    /** Pedido novo: sem itens, sem cliente, sem entrega e sem pagamento. */
    function limpar() {
        setRodapeAberto(false);
        setDoWhatsApp(null);
        setAConferir([]);
        setItens([]);
        setCliente('');
        setBuscaDoCliente('');
        setCadastrando(false);
        setComoRecebe('balcao');
        setPeloWhatsapp(false);
        setEndereco('');
        setTaxaDigitada('');
        setPartes([]);
        setPagando(null);
        setMontando(null);
    }

    function cancelarPedido() {
        setDesfeito({ itens, cliente, comoRecebe, endereco, taxaDigitada, peloWhatsapp, doWhatsApp, aConferir });
        limpar();
        voltarABusca();
    }

    function tocar(produto: Produto) {
        if (!catalogo || !produto.disponivel) return;
        if (gruposDe(catalogo, produto).length > 0) {
            setMontando(produto);
            return;
        }
        const inclui = produto.combo ? itensFixos(catalogo, produto) : [];
        colocar({ produto, escolhas: [], observacao: '', inclui, preco_centavos: produto.preco_centavos });
    }

    /** Enter na busca coloca o primeiro produto da lista e limpa a busca para o próximo. */
    function colocarDaBusca() {
        const primeiro = produtos.find((produto) => produto.disponivel);
        if (!termo.trim() || !primeiro) return;
        tocar(primeiro);
        setTermo('');
    }

    return (
        <>
            <Head title="PDV" />
            <div className="grid flex-1 grid-cols-1 gap-6 p-4 md:p-6 lg:grid-cols-[1fr_24rem]">
                <section aria-label="Produtos" className="flex flex-col gap-4">
                    <FalhasDeImpressao falhas={impressoes_com_falha} />
                    <div className="flex flex-col gap-1">
                        <label htmlFor={busca} className="font-semibold">
                            Buscar produto
                        </label>
                        <div className="relative">
                            <Search
                                aria-hidden
                                className="pointer-events-none absolute top-1/2 left-3 size-5 -translate-y-1/2 text-chapa-suave"
                            />
                            <input
                                ref={campoDeBusca}
                                id={busca}
                                type="search"
                                name="busca"
                                autoComplete="off"
                                spellCheck={false}
                                // No caixa (tela larga, com teclado) o operador digita o nome assim que a
                                // tela abre. No celular, não: o teclado virtual cobriria a tela.
                                // eslint-disable-next-line jsx-a11y/no-autofocus
                                autoFocus={larga}
                                placeholder="Nome do produto; Enter coloca o primeiro"
                                value={termo}
                                onChange={(evento) => setTermo(evento.target.value)}
                                onKeyDown={(evento) => {
                                    if (evento.key !== 'Enter') return;
                                    evento.preventDefault();
                                    colocarDaBusca();
                                }}
                                className="min-h-14 w-full rounded-ui border-2 border-chapa-suave bg-papel pr-3 pl-11 text-produto text-chapa transition-[border-color] duration-(--duracao-toque) ease-toque placeholder:text-chapa-suave hover:border-chapa focus-visible:border-azulejo"
                            />
                        </div>
                    </div>
                    {pagando !== null ? (
                        <PainelDePagamento
                            ref={painel}
                            total={aPagar}
                            pix={pix}
                            venda={venda}
                            aoPagarPix={pagarPix}
                            partes={partes}
                            forma={pagando}
                            recebido={recebido}
                            aoMudarRecebido={setRecebido}
                            aoTrocarForma={(forma) => abrirPagamento(forma)}
                            aoMudarPartes={(novas) => {
                                setPartes(novas);
                                setRecebido(dinheiro(aPagar - somaDasPartes(novas)));
                            }}
                            aoVoltar={voltar}
                        />
                    ) : catalogo !== null && montando !== null ? (
                        <PainelDeOpcoes
                            key={montando.id}
                            catalogo={catalogo}
                            produto={montando}
                            aoVoltar={voltar}
                            aoAdicionar={(montado) => {
                                colocar(montado);
                                setMontando(null);
                                voltarABusca();
                            }}
                        />
                    ) : catalogo === null ? (
                        <Carregando texto="Carregando o cardápio" />
                    ) : catalogo.produtos.length === 0 ? (
                        <Vazio
                            titulo="Nenhum produto cadastrado."
                            acao={
                                <Link href="/produtos" className="font-semibold underline">
                                    Cadastrar produtos
                                </Link>
                            }
                        >
                            Os produtos aparecem aqui em botões grandes, separados por categoria, assim que forem
                            cadastrados.
                        </Vazio>
                    ) : (
                        <>
                            <div role="group" aria-label="Categorias" className="flex flex-wrap gap-2">
                                {[{ id: null, nome: 'Todos' }, ...categoriasComProduto].map((cat) => (
                                    <Botao
                                        key={cat.id ?? 'todos'}
                                        aria-pressed={categoria === cat.id && !termo}
                                        className="aria-pressed:bg-chapa aria-pressed:text-papel"
                                        onClick={() => {
                                            setCategoria(cat.id);
                                            setTermo('');
                                        }}
                                    >
                                        {cat.nome}
                                    </Botao>
                                ))}
                            </div>
                            {produtos.length === 0 ? (
                                <Vazio titulo="Nenhum produto encontrado.">Confira o nome ou limpe a busca.</Vazio>
                            ) : (
                                <ul
                                    aria-label="Produtos"
                                    className="grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-4"
                                >
                                    {produtos.map((produto) => (
                                        <li key={produto.id} className="flex">
                                            <BotaoDoProduto produto={produto} aoTocar={() => tocar(produto)} />
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </>
                    )}
                </section>
                <div ref={comanda} className="flex scroll-mt-4 flex-col *:flex-1">
                    <Comanda
                        numero="Pedido"
                        rotulo="Pedido em aberto"
                        rodape={
                            <p className="placa flex items-baseline justify-between text-preco">
                                <span>Total</span>
                                <span className="text-placa">
                                    <NumeroAnimado valor={aPagar} formato="dinheiro" />
                                </span>
                            </p>
                        }
                    >
                        {doWhatsApp && (
                            <div role="status" className="flex flex-col gap-2 rounded-ui bg-balcao p-3">
                                <p className="font-semibold">
                                    Pedido do WhatsApp de {telefone(doWhatsApp.telefone)}: confira os itens antes de
                                    receber.
                                </p>
                                {aConferir.map((item) =>
                                    item.produto ? (
                                        <Botao
                                            key={item.produto_id}
                                            onClick={() => {
                                                // Uma unidade por montagem: o botão fica até montar todas.
                                                tocar(item.produto!);
                                                setAConferir((antes) =>
                                                    antes.flatMap((outro) =>
                                                        outro !== item
                                                            ? [outro]
                                                            : outro.quantidade > 1
                                                              ? [{ ...outro, quantidade: outro.quantidade - 1 }]
                                                              : [],
                                                    ),
                                                );
                                            }}
                                        >
                                            Escolher as opções: {item.quantidade}× {item.produto.nome}
                                        </Botao>
                                    ) : (
                                        <p key={item.produto_id} className="text-ketchup">
                                            {item.quantidade}× produto {item.produto_id}: fora do catálogo ou
                                            indisponível.
                                        </p>
                                    ),
                                )}
                            </div>
                        )}
                        {pedidoWhatsApp?.estado === 'lancado' && (
                            <p role="status" className="font-semibold">
                                Este pedido do WhatsApp já foi lançado no pedido {pedidoWhatsApp.venda}.
                            </p>
                        )}
                        {itens.length === 0 ? (
                            <div className="flex flex-col gap-2">
                                {ultimaVenda && (
                                    <p role="status" className="placa text-preco">
                                        Pedido {ultimaVenda.numero}
                                        {ultimaVenda.troco > 0 && (
                                            <>
                                                {' '}
                                                · Troco{' '}
                                                <span className="numeros text-placa">{reais(ultimaVenda.troco)}</span>
                                            </>
                                        )}
                                    </p>
                                )}
                                <p className="text-chapa-suave">Nenhum item no pedido.</p>
                                {desfeito && (
                                    <Botao
                                        className="self-start"
                                        onClick={() => {
                                            setItens(desfeito.itens);
                                            setCliente(desfeito.cliente);
                                            setComoRecebe(desfeito.comoRecebe);
                                            setEndereco(desfeito.endereco);
                                            setTaxaDigitada(desfeito.taxaDigitada);
                                            setPeloWhatsapp(desfeito.peloWhatsapp);
                                            setDoWhatsApp(desfeito.doWhatsApp);
                                            setAConferir(desfeito.aConferir);
                                            setDesfeito(null);
                                        }}
                                    >
                                        Desfazer o cancelamento
                                    </Botao>
                                )}
                            </div>
                        ) : (
                            <ul aria-label="Itens do pedido" className="flex flex-col gap-3">
                                {conferidos.map((item) => (
                                    <LinhaDoPedido
                                        key={item.chave}
                                        item={item}
                                        aoMudarObservacao={(observacao) =>
                                            setItens((atuais) =>
                                                atuais.map((outro) =>
                                                    outro.chave === item.chave ? { ...outro, observacao } : outro,
                                                ),
                                            )
                                        }
                                        aoMudarQuantidade={(quantidade) =>
                                            setItens((atuais) =>
                                                atuais.map((outro) =>
                                                    outro.chave === item.chave ? { ...outro, quantidade } : outro,
                                                ),
                                            )
                                        }
                                        aoTirar={() =>
                                            setItens((atuais) => atuais.filter((outro) => outro.chave !== item.chave))
                                        }
                                    />
                                ))}
                            </ul>
                        )}
                        <fieldset className="flex flex-wrap gap-x-4 gap-y-1">
                            <legend className="text-apoio font-semibold">Como recebe</legend>
                            {COMO_RECEBE.map((opcao) => (
                                <label key={opcao.valor} className="flex min-h-11 items-center gap-2">
                                    <input
                                        type="radio"
                                        name="como-recebe"
                                        checked={comoRecebe === opcao.valor}
                                        onChange={() => setComoRecebe(opcao.valor)}
                                    />
                                    {opcao.nome}
                                </label>
                            ))}
                        </fieldset>
                        {whatsapp && (
                            <label className="flex min-h-11 items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked={peloWhatsapp}
                                    onChange={(evento) => setPeloWhatsapp(evento.target.checked)}
                                />
                                Pedido do WhatsApp
                            </label>
                        )}
                        {cadastrando ? (
                            <NovoCliente
                                entrega={comoRecebe === 'entrega'}
                                aoFechar={() => setCadastrando(false)}
                                aoSalvar={(novo) => {
                                    setCliente(String(novo.id));
                                    setEndereco(novo.enderecos.length > 0 ? String(novo.enderecos.at(-1)!.id) : '');
                                    setBuscaDoCliente('');
                                    setCadastrando(false);
                                }}
                            />
                        ) : (
                            <div className="flex flex-col gap-1">
                                <div className="flex items-baseline justify-between gap-2">
                                    <label htmlFor={campoDoCliente} className="text-apoio font-semibold">
                                        Cliente
                                    </label>
                                    <button
                                        type="button"
                                        onClick={() => setCadastrando(true)}
                                        className="min-h-11 text-apoio font-semibold underline"
                                    >
                                        Novo cliente
                                    </button>
                                </div>
                                {clientes.length > 0 && (
                                    <input
                                        type="search"
                                        aria-label="Buscar cliente"
                                        value={buscaDoCliente}
                                        onChange={(evento) => setBuscaDoCliente(evento.target.value)}
                                        placeholder="Buscar por nome ou telefone"
                                        autoComplete="off"
                                        className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                                    />
                                )}
                                <select
                                    id={campoDoCliente}
                                    value={cliente}
                                    onChange={(evento) => {
                                        setCliente(evento.target.value);
                                        setEndereco('');
                                    }}
                                    className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa transition-[border-color] duration-(--duracao-toque) ease-toque hover:border-chapa focus-visible:border-azulejo"
                                >
                                    <option value="">Sem cliente</option>
                                    {clientesAchados.map((outro) => (
                                        <option key={outro.id} value={outro.id}>
                                            {outro.nome}, {telefone(outro.telefone)}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        )}
                        {comoRecebe === 'entrega' && cliente && (
                            <div className="flex flex-col gap-1">
                                <label htmlFor={campoDoEndereco} className="text-apoio font-semibold">
                                    Endereço da entrega
                                </label>
                                <select
                                    id={campoDoEndereco}
                                    value={endereco}
                                    onChange={(evento) => setEndereco(evento.target.value)}
                                    className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                                >
                                    <option value="">Escolha o endereço</option>
                                    {enderecosDoCliente.map((outro) => (
                                        <option key={outro.id} value={outro.id}>
                                            {outro.resumo}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        )}
                        {comoRecebe === 'entrega' && endereco && taxaCalculada === null && (
                            <label className="flex flex-col gap-1">
                                <span className="text-apoio font-semibold">Taxa de entrega (R$)</span>
                                <input
                                    inputMode="decimal"
                                    value={taxaDigitada}
                                    onChange={(evento) => setTaxaDigitada(evento.target.value)}
                                    className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                                />
                            </label>
                        )}
                        {comoRecebe === 'entrega' && taxa !== null && taxa > 0 && (
                            <p className="numeros">Taxa de entrega: {reais(taxa)}</p>
                        )}
                        {faltaEntrega && conferidos.length > 0 && (
                            <p role="status" className="font-semibold text-chapa">
                                {clientes.length === 0
                                    ? 'Entrega: cadastre o cliente em "Novo cliente".'
                                    : !cliente
                                      ? 'Entrega: escolha o cliente.'
                                      : enderecosDoCliente.length === 0
                                        ? 'Entrega: o cliente não tem endereço. Cadastre na tela Clientes.'
                                        : !endereco
                                          ? 'Entrega: escolha o endereço.'
                                          : 'Entrega: informe a taxa.'}
                            </p>
                        )}
                        {conferindo && (
                            <p role="status" className="font-semibold text-chapa">
                                Conferindo o estoque…
                            </p>
                        )}
                        {faltaEstoque && (
                            <p
                                role={faltaEstoque.bloqueia ? 'alert' : 'status'}
                                className={`font-semibold ${faltaEstoque.bloqueia ? 'text-ketchup' : 'text-chapa'}`}
                            >
                                {faltaEstoque.texto}
                            </p>
                        )}
                        {temIndisponivel && (
                            <p role="alert" className="font-semibold text-ketchup">
                                Tire os itens indisponíveis para receber.
                            </p>
                        )}
                        {!lojaAberta && abertura && <LojaFechada modo={abertura.modo} />}
                        {lojaAberta && !caixaAberto && (
                            <AbrirCaixaAqui aparelho={aparelho} temItens={itens.length > 0} />
                        )}
                    </Comanda>
                </div>
            </div>
            <footer className="sticky bottom-(--barra-sem-internet) flex flex-wrap items-center gap-3 border-t border-linha bg-papel px-4 pt-3 pb-[max(0.75rem,env(safe-area-inset-bottom))] md:px-6">
                {!larga && !rodapeAberto ? (
                    <Botao
                        variante="principal"
                        className="min-h-14 w-full"
                        disabled={itens.length === 0}
                        onClick={() => {
                            setRodapeAberto(true);
                            comanda.current?.scrollIntoView({ behavior: 'smooth' });
                        }}
                    >
                        {quantos === 1 ? '1 item' : `${quantos} itens`} · Receber {reais(aPagar)}
                    </Botao>
                ) : (
                    <>
                        <Botao
                            atalho="F2"
                            className="min-h-14"
                            disabled={!podeReceber}
                            onClick={() => abrirPagamento('dinheiro')}
                        >
                            Dinheiro
                        </Botao>
                        <Botao
                            atalho="F3"
                            className="min-h-14"
                            disabled={!podeReceber}
                            onClick={() => abrirPagamento('cartao')}
                        >
                            Cartão
                        </Botao>
                        <Botao
                            atalho="F4"
                            className="min-h-14"
                            disabled={!podeReceber || !pix}
                            aria-describedby={pix ? undefined : 'pix-sem-chave'}
                            onClick={() => abrirPagamento('pix')}
                        >
                            Pix
                        </Botao>
                        {!pix && (
                            <p id="pix-sem-chave" className="text-apoio text-chapa-suave">
                                Pix: a loja ainda não cadastrou a chave.{' '}
                                {pode_cadastrar_pix && (
                                    <Link href="/pix" className="font-semibold text-chapa underline">
                                        Cadastrar chave Pix
                                    </Link>
                                )}
                            </p>
                        )}
                        {comoRecebe !== 'balcao' && partes.length === 0 && (
                            <Botao className="min-h-14" disabled={!podeReceber} onClick={() => void confirmar([])}>
                                {comoRecebe === 'entrega' ? 'Paga na entrega' : 'Paga na retirada'}
                            </Botao>
                        )}
                        <Botao
                            variante="destrutivo"
                            className="min-h-14"
                            disabled={itens.length === 0}
                            onClick={cancelarPedido}
                        >
                            Cancelar pedido
                        </Botao>
                        <Botao
                            variante="principal"
                            atalho="F9"
                            className="min-h-14 md:ml-auto"
                            disabled={!podeReceber}
                            onClick={receber}
                        >
                            {pagando === 'pix' ? `Confirmar Pix ${reais(falta)}` : `Receber ${reais(aPagar)}`}
                        </Botao>
                    </>
                )}
            </footer>
        </>
    );
}

PDV.layout = naOperacao;

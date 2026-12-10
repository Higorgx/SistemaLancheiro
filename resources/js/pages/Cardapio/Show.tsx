import { Head, router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { chaveDoUltimoPedido, type Catalogo, type Produto } from '@/catalogo';
import { ContaDoCardapio, type ClienteDoCardapio } from '@/components/conta-do-cardapio';
import {
    EntregaDoPedido,
    OPCAO,
    textoDosMinutos,
    type EscolhaDeEntrega,
    type RegraDeEntrega,
} from '@/components/entrega-do-pedido';
import { gruposDe, PainelDeOpcoes, type Escolha, type ItemMontado } from '@/components/painel-de-opcoes';
import { Aviso, Botao, Campo, Comanda, Vazio } from '@/components/ui';
import { centavos, dinheiro, reais } from '@/formatos';

interface Props {
    loja: string;
    catalogo: Catalogo;
    entrega: RegraDeEntrega;
    /** A loja tem chave Pix: o cliente pode pagar pelo QR Code depois de confirmar. */
    recebe_pix: boolean;
    /** Aberto pelo QR Code da mesa: o pedido vai para a comanda dela. */
    mesa: { codigo: string; nome: string; chamado: 'garcom' | 'conta' | null } | null;
    /** Só pelo QR do balcão: mesas para onde a loja leva a retirada; vazio no link do delivery. */
    mesas_para_levar: string[];
    imagens: { logo: string | null; banner: string | null };
    /** Horário e pausa (H120); a mesa não passa por eles. */
    funcionamento: { aberto: boolean; texto: string };
    /** Cliente que entrou na conta neste aparelho (D-124). */
    cliente: ClienteDoCardapio | null;
}

type Pagamento = 'pix_chave' | 'dinheiro' | 'cartao';

interface ItemDoPedido {
    chave: number;
    produto_id: number;
    nome: string;
    preco_centavos: number;
    quantidade: number;
    escolhas: Escolha[];
    observacao: string;
    inclui: string[];
}

let proximaChave = 1;

/** Item de um pedido anterior: o guardado no aparelho ou o que veio da conta do cliente. */
type ItemAnterior = Omit<ItemDoPedido, 'chave' | 'escolhas'> & {
    escolhas: { opcao_id: number; nome: string }[];
};

/** Refaz um pedido com o cardápio de agora: preço atual, e sai o que não está disponível. */
function refazer(catalogo: Catalogo, anteriores: ItemAnterior[]): { itens: ItemDoPedido[]; sairam: string[] } {
    const itens: ItemDoPedido[] = [];
    const sairam: string[] = [];
    for (const item of anteriores) {
        const produto = catalogo.produtos.find((outro) => outro.id === item.produto_id);
        const grupos = produto ? gruposDe(catalogo, produto) : [];
        const escolhas = item.escolhas.map((escolha): Escolha | null => {
            for (const grupo of grupos) {
                const opcao = grupo.opcoes.find((outra) => outra.id === escolha.opcao_id);
                const disponivel =
                    opcao &&
                    (opcao.produto_id === null || catalogo.produtos.some((outro) => outro.id === opcao.produto_id));
                if (disponivel)
                    return {
                        grupo_id: grupo.id,
                        grupo: grupo.nome,
                        opcao_id: opcao.id,
                        nome: opcao.nome,
                        preco_centavos: opcao.preco_centavos,
                    };
            }
            return null;
        });
        const completo = grupos.every(
            (grupo) => escolhas.filter((escolha) => escolha?.grupo_id === grupo.id).length >= grupo.minimo,
        );
        if (!produto || escolhas.includes(null) || !completo) {
            sairam.push(item.nome);
            continue;
        }
        const validas = escolhas.filter((escolha) => escolha !== null);
        itens.push({
            ...item,
            chave: proximaChave++,
            nome: produto.nome,
            escolhas: validas,
            preco_centavos:
                produto.preco_centavos + validas.reduce((soma, escolha) => soma + escolha.preco_centavos, 0),
        });
    }
    return { itens, sairam };
}

/** O último pedido feito neste aparelho. */
function ultimoDoAparelho(link: string): ItemAnterior[] {
    try {
        return JSON.parse(localStorage.getItem(chaveDoUltimoPedido(link)) ?? '[]') as ItemAnterior[];
    } catch {
        return [];
    }
}

/** Chamar o garçom e pedir a conta pelo QR da mesa (H122): um chamado aberto por vez. */
function ChamarNaMesa({ mesa }: { mesa: NonNullable<Props['mesa']> }) {
    const pagina = usePage();
    const caminho = new URL(pagina.url, window.location.origin).pathname;
    const erro = pagina.props.errors?.mesa;
    const [enviando, setEnviando] = useState(false);
    if (mesa.chamado) {
        return (
            <p role="status" className="self-start rounded-ui bg-trilho-texto/15 px-2 py-1 font-semibold">
                {mesa.chamado === 'conta' ? 'Conta pedida. O garçom já vem.' : 'Garçom chamado. Já vem.'}
            </p>
        );
    }
    const chamar = (tipo: 'garcom' | 'conta') =>
        router.post(
            `${caminho}/chamados`,
            { mesa: mesa.codigo, tipo },
            { preserveScroll: true, onStart: () => setEnviando(true), onFinish: () => setEnviando(false) },
        );
    return (
        <div className="flex flex-wrap gap-2">
            <Botao disabled={enviando} onClick={() => chamar('garcom')}>
                Chamar garçom
            </Botao>
            <Botao disabled={enviando} onClick={() => chamar('conta')}>
                Pedir a conta
            </Botao>
            {erro && (
                <p role="alert" className="basis-full text-ketchup">
                    {erro}
                </p>
            )}
        </div>
    );
}

/** Cardápio digital no celular do cliente, sem login (H64, H65, docs/design.md 6.4). */
export default function Cardapio({
    loja,
    catalogo,
    entrega,
    recebe_pix: recebePix,
    mesa,
    mesas_para_levar: mesasParaLevar,
    imagens,
    funcionamento,
    cliente: clienteInicial,
}: Props) {
    const { categorias, produtos } = catalogo;
    const endereco = new URL(usePage().url, window.location.origin);
    const link = endereco.pathname;
    const [deNovo, setDeNovo] = useState(() =>
        !mesa && endereco.searchParams.has('de_novo')
            ? refazer(catalogo, ultimoDoAparelho(link))
            : { itens: [], sairam: [] },
    );
    const [itens, setItens] = useState<ItemDoPedido[]>(deNovo.itens);
    const [montando, setMontando] = useState<Produto | null>(null);
    const [vendoPedido, setVendoPedido] = useState(false);
    const [enviando, setEnviando] = useState(false);
    const [erro, setErro] = useState<string | null>(null);
    const [escolha, setEscolha] = useState<EscolhaDeEntrega | null>(null);
    const [pagamento, setPagamento] = useState<Pagamento | null>(null);
    const [trocoPara, setTrocoPara] = useState('');
    const [celular, setCelular] = useState(clienteInicial?.telefone ?? '');
    const [nome, setNome] = useState(clienteInicial?.nome.split(' ')[0] ?? '');
    const [cliente, setCliente] = useState(clienteInicial);
    const [salvarEndereco, setSalvarEndereco] = useState(true);
    const entrou = (novo: ClienteDoCardapio | null) => {
        setCliente(novo);
        if (novo) {
            setNome((atual) => atual || novo.nome.split(' ')[0]);
            setCelular((atual) => atual || novo.telefone);
        }
    };
    const noLocal = endereco.searchParams.has('no_local');
    const taxa = escolha?.taxa_centavos ?? 0;
    const quantidade = itens.reduce((soma, item) => soma + item.quantidade, 0);
    const total = itens.reduce((soma, item) => soma + item.preco_centavos * item.quantidade, 0);
    const troco = pagamento === 'dinheiro' && trocoPara.trim() !== '' ? centavos(trocoPara) : null;
    const erroDoTroco =
        pagamento === 'dinheiro' && trocoPara.trim() !== '' && (troco === null || troco < total + taxa)
            ? `Informe um valor a partir de ${reais(total + taxa)}.`
            : null;
    const retirada = !mesa && escolha?.tipo_de_entrega === 'retirada';
    const digitosDoCelular = celular.replace(/\D/g, '').length;
    const erroDoCelular =
        retirada && digitosDoCelular > 0 && digitosDoCelular !== 10 && digitosDoCelular !== 11
            ? 'Informe o celular com DDD, como (51) 99999-0000.'
            : null;
    const fechado = !mesa && !funcionamento.aberto;
    const faltaParaOMinimo =
        !mesa && escolha?.tipo_de_entrega === 'entrega' ? Math.max(0, (entrega.minimo_centavos ?? 0) - total) : 0;
    const podeConfirmar = mesa
        ? itens.length > 0
        : !fechado &&
          faltaParaOMinimo === 0 &&
          itens.length > 0 &&
          escolha !== null &&
          escolha.taxa_centavos !== null &&
          escolha.levar_na_mesa?.trim() !== '' &&
          pagamento !== null &&
          erroDoTroco === null &&
          erroDoCelular === null &&
          (!retirada || nome.trim() !== '');

    const adicionar = (montado: ItemMontado) => {
        const simples = montado.escolhas.length === 0 && !montado.observacao && montado.inclui.length === 0;
        const igual = simples
            ? itens.find(
                  (item) =>
                      item.produto_id === montado.produto.id &&
                      item.escolhas.length === 0 &&
                      !item.observacao &&
                      item.inclui.length === 0,
              )
            : undefined;
        if (igual) {
            mudarQuantidade(igual.chave, 1);
            setMontando(null);
            return;
        }
        setItens((atuais) => [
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
        ]);
        setMontando(null);
    };

    const escolher = (produto: Produto) => {
        if (produto.combo || gruposDe(catalogo, produto).length > 0) setMontando(produto);
        else
            adicionar({
                produto,
                escolhas: [],
                observacao: '',
                inclui: [],
                preco_centavos: produto.preco_centavos,
            });
    };

    const mudarQuantidade = (chave: number, diferenca: number) =>
        setItens((atuais) =>
            atuais
                .map((item) => (item.chave === chave ? { ...item, quantidade: item.quantidade + diferenca } : item))
                .filter((item) => item.quantidade > 0),
        );

    const confirmar = () =>
        router.post(
            `${window.location.pathname}/pedidos`,
            {
                catalogo_versao: catalogo.versao,
                total_centavos: total,
                itens: itens.map((item) => ({
                    produto_id: item.produto_id,
                    quantidade: item.quantidade,
                    preco_centavos: item.preco_centavos,
                    observacao: item.observacao || null,
                    opcoes: item.escolhas.map((escolha) => escolha.opcao_id),
                })),
                tipo_de_entrega: mesa ? 'mesa' : escolha?.tipo_de_entrega,
                mesa: mesa?.codigo,
                endereco: escolha?.endereco,
                latitude: escolha?.latitude,
                longitude: escolha?.longitude,
                taxa_centavos: taxa,
                pagamento,
                troco_para_centavos: troco,
                celular: retirada && celular.trim() ? celular : null,
                levar_na_mesa: retirada ? escolha?.levar_na_mesa || null : null,
                no_local: noLocal,
                salvar_endereco: Boolean(cliente) && escolha?.tipo_de_entrega === 'entrega' && salvarEndereco,
                nome: retirada ? nome.trim() : null,
                origem: new URLSearchParams(window.location.search).get('origem'),
            },
            {
                onStart: () => {
                    setEnviando(true);
                    setErro(null);
                },
                onFinish: () => setEnviando(false),
                onSuccess: () => {
                    if (!mesa) localStorage.setItem(chaveDoUltimoPedido(link), JSON.stringify(itens));
                },
                onError: (erros) => {
                    setErro(Object.values(erros)[0] ?? 'Não foi possível enviar o pedido.');
                    router.reload({ only: ['catalogo'] });
                },
            },
        );

    if (montando) {
        return (
            <div className="mx-auto flex min-h-dvh max-w-xl flex-col bg-papel px-4 py-4">
                <Head title={`${montando.nome} — ${loja}`} />
                <PainelDeOpcoes
                    catalogo={catalogo}
                    produto={montando}
                    aoAdicionar={adicionar}
                    aoVoltar={() => setMontando(null)}
                />
            </div>
        );
    }

    if (vendoPedido) {
        return (
            <div className="mx-auto flex min-h-dvh max-w-xl flex-col gap-6 bg-balcao px-4 pt-4 pb-32">
                <Head title={`Seu pedido — ${loja}`} />
                <div>
                    <Botao onClick={() => setVendoPedido(false)}>Continuar escolhendo</Botao>
                </div>
                <Comanda
                    numero="Seu pedido"
                    rotulo="Seu pedido"
                    cabecalho={<p className="text-chapa-suave">{loja}</p>}
                    rodape={
                        <>
                            {taxa > 0 && (
                                <p className="flex justify-between">
                                    <span>Taxa de entrega</span>
                                    <span className="numeros">{dinheiro(taxa)}</span>
                                </p>
                            )}
                            <p className="placa flex justify-between text-preco">
                                <span>Total</span>
                                <span>{reais(total + taxa)}</span>
                            </p>
                        </>
                    }
                >
                    {itens.length === 0 && <p>Nenhum item no pedido.</p>}
                    {itens.map((item) => (
                        <div key={item.chave} className="flex items-start gap-3 py-1">
                            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                <p className="font-semibold">{item.nome}</p>
                                {[...item.inclui, ...item.escolhas.map((escolha) => escolha.nome)].map((linha) => (
                                    <p key={linha} className="text-apoio text-chapa-suave">
                                        {linha}
                                    </p>
                                ))}
                                {item.observacao && <p className="text-apoio italic">{item.observacao}</p>}
                                <p className="numeros text-apoio">{dinheiro(item.preco_centavos * item.quantidade)}</p>
                            </div>
                            <div className="flex shrink-0 items-center gap-1">
                                <button
                                    type="button"
                                    aria-label={`Tirar um ${item.nome}`}
                                    onClick={() => mudarQuantidade(item.chave, -1)}
                                    className="pressiona flex size-11 items-center justify-center rounded-ui border-[1.5px] border-chapa text-preco leading-none"
                                >
                                    −
                                </button>
                                <span className="numeros w-8 text-center font-bold" aria-live="polite">
                                    {item.quantidade}
                                </span>
                                <button
                                    type="button"
                                    aria-label={`Mais um ${item.nome}`}
                                    onClick={() => mudarQuantidade(item.chave, 1)}
                                    className="pressiona flex size-11 items-center justify-center rounded-ui border-[1.5px] border-chapa text-preco leading-none"
                                >
                                    +
                                </button>
                            </div>
                        </div>
                    ))}
                </Comanda>
                {mesa ? (
                    <div className="rounded-ui bg-papel p-4">
                        <p className="text-produto font-bold">Na mesa {mesa.nome}</p>
                        <p className="text-apoio text-chapa-suave">
                            O pedido vai para a conta da mesa. Você paga quando fechar a conta.
                        </p>
                    </div>
                ) : (
                    <div className="flex flex-col gap-4 rounded-ui bg-papel p-4">
                        <ContaDoCardapio cliente={cliente} aoMudar={entrou} />
                        <EntregaDoPedido
                            regra={entrega}
                            mesas={mesasParaLevar}
                            soRetirada={noLocal}
                            cliente={cliente}
                            aoMudar={setEscolha}
                        />
                        {cliente && escolha?.tipo_de_entrega === 'entrega' && (
                            <label className="flex min-h-11 items-center gap-3">
                                <input
                                    type="checkbox"
                                    className="size-5 accent-chapa"
                                    checked={salvarEndereco}
                                    onChange={(evento) => setSalvarEndereco(evento.target.checked)}
                                />
                                Salvar este endereço na minha conta
                            </label>
                        )}
                        {retirada && (
                            <div className="mt-3 flex flex-col gap-3">
                                <Campo
                                    rotulo="Seu nome"
                                    autoComplete="given-name"
                                    required
                                    maxLength={80}
                                    value={nome}
                                    onChange={(evento) => setNome(evento.target.value)}
                                    ajuda="Chamamos por ele no painel quando o pedido ficar pronto."
                                />
                                <Campo
                                    rotulo="Celular com DDD (opcional)"
                                    mascara="telefone"
                                    autoComplete="tel"
                                    value={celular}
                                    onChange={(evento) => setCelular(evento.target.value)}
                                    placeholder="(51) 99999-0000"
                                    ajuda="Se você já falou com a loja pelo WhatsApp, avisamos por lá quando ficar pronto."
                                    erro={erroDoCelular ?? undefined}
                                />
                            </div>
                        )}
                        {faltaParaOMinimo > 0 && (
                            <p role="status" className="mt-3 font-semibold">
                                Pedido mínimo para entrega: {reais(entrega.minimo_centavos!)}. Faltam{' '}
                                {reais(faltaParaOMinimo)}.
                            </p>
                        )}
                    </div>
                )}
                {!mesa && (
                    <fieldset className="flex flex-col gap-2 rounded-ui bg-papel p-4">
                        <legend className="float-left mb-2 w-full text-produto font-bold">Como vai pagar?</legend>
                        {recebePix && (
                            <label className={OPCAO}>
                                <input
                                    type="radio"
                                    name="pagamento"
                                    className="size-5 accent-chapa"
                                    checked={pagamento === 'pix_chave'}
                                    onChange={() => setPagamento('pix_chave')}
                                />
                                <span className="flex flex-col">
                                    Pix
                                    <span className="text-apoio font-normal text-chapa-suave">
                                        O QR Code aparece depois de confirmar.
                                    </span>
                                </span>
                            </label>
                        )}
                        <label className={OPCAO}>
                            <input
                                type="radio"
                                name="pagamento"
                                className="size-5 accent-chapa"
                                checked={pagamento === 'cartao'}
                                onChange={() => setPagamento('cartao')}
                            />
                            <span className="flex flex-col">
                                Cartão de crédito ou débito
                                <span className="text-apoio font-normal text-chapa-suave">
                                    {escolha?.tipo_de_entrega === 'entrega'
                                        ? 'Na maquininha, quando o pedido chegar.'
                                        : 'Na maquininha, quando for retirar.'}
                                </span>
                            </span>
                        </label>
                        <label className={OPCAO}>
                            <input
                                type="radio"
                                name="pagamento"
                                className="size-5 accent-chapa"
                                checked={pagamento === 'dinheiro'}
                                onChange={() => setPagamento('dinheiro')}
                            />
                            Dinheiro
                        </label>
                        {pagamento === 'dinheiro' && (
                            <Campo
                                rotulo="Troco para quanto?"
                                ajuda="Deixe em branco se não precisa de troco."
                                erro={erroDoTroco ?? undefined}
                                value={trocoPara}
                                onChange={(evento) => setTrocoPara(evento.target.value)}
                                inputMode="decimal"
                                autoComplete="off"
                                placeholder="50,00"
                            />
                        )}
                    </fieldset>
                )}
                {erro && (
                    <Aviso tom="erro">
                        <p>{erro}</p>
                    </Aviso>
                )}
                <div className="fixed inset-x-0 bottom-0 z-20 mx-auto max-w-xl bg-balcao px-4 pt-2 pb-[max(0.75rem,env(safe-area-inset-bottom))]">
                    {fechado && (
                        <p id="motivo-fechado" className="pb-2 text-center font-semibold">
                            {funcionamento.texto}. Dá para montar o pedido, mas não confirmar agora.
                        </p>
                    )}
                    <Botao
                        variante="principal"
                        className="min-h-14 w-full"
                        aria-describedby={fechado ? 'motivo-fechado' : undefined}
                        disabled={!podeConfirmar || enviando}
                        onClick={confirmar}
                    >
                        {enviando ? 'Enviando…' : `Confirmar pedido ${reais(total + taxa)}`}
                    </Botao>
                </div>
            </div>
        );
    }

    const noPedido = (produto: Produto) =>
        itens.filter((item) => item.produto_id === produto.id).reduce((soma, item) => soma + item.quantidade, 0);
    const nomeDoProduto = new Map(produtos.map((produto) => [produto.id, produto.nome]));
    const incluiNoCombo = (produto: Produto) =>
        catalogo.itens_do_combo
            .filter((item) => item.combo_id === produto.id)
            .map((item) => `${item.quantidade} ${nomeDoProduto.get(item.produto_id) ?? ''}`)
            .join(', ');

    return (
        <div className="mx-auto flex min-h-dvh max-w-xl flex-col bg-papel">
            <Head title={`Cardápio — ${loja}`} />
            <header className="relative isolate overflow-hidden bg-trilho text-trilho-texto">
                {imagens.banner && (
                    <>
                        <img
                            src={imagens.banner}
                            alt=""
                            className="absolute inset-0 -z-10 size-full object-cover"
                            fetchPriority="high"
                        />
                        {/* Escurece embaixo para o nome ler bem sobre qualquer foto. */}
                        <div className="absolute inset-0 -z-10 bg-linear-to-t from-trilho via-trilho/70 to-trilho/10" />
                    </>
                )}
                <div className={`flex flex-col gap-3 px-4 pb-6 ${imagens.banner ? 'pt-28' : 'pt-8'}`}>
                    {imagens.logo && (
                        <img
                            src={imagens.logo}
                            alt={`Logo de ${loja}`}
                            width={72}
                            height={72}
                            className="size-18 rounded-ui border-2 border-trilho-texto object-cover"
                        />
                    )}
                    <h1 className="placa text-placa-g break-words">{loja}</h1>
                    {!mesa && (
                        <p
                            role="status"
                            className={`self-start rounded-ui px-2 py-1 font-semibold ${
                                funcionamento.aberto ? 'bg-trilho-texto/15' : 'bg-ketchup text-sobre-ketchup'
                            }`}
                        >
                            {funcionamento.texto}
                        </p>
                    )}
                    <p className="text-apoio opacity-90">
                        {mesa
                            ? `Mesa ${mesa.nome}: peça daqui, o pedido vai direto para a cozinha`
                            : entrega.regra === null
                              ? 'Retirada no balcão'
                              : `Entrega em ${textoDosMinutos(entrega.minutos.entrega) ?? 'pouco tempo'} ou retirada no balcão`}
                    </p>
                    {mesa && <ChamarNaMesa mesa={mesa} />}
                </div>
            </header>
            {categorias.length > 0 && <NavDeCategorias categorias={categorias} />}
            <main id="conteudo" className="flex flex-1 flex-col px-4 pb-28">
                {deNovo.sairam.length > 0 && (
                    <div className="mt-4">
                        <Aviso tom="atencao">
                            <p>Não estão disponíveis agora e saíram do pedido: {deNovo.sairam.join(', ')}.</p>
                        </Aviso>
                    </div>
                )}
                {!mesa && cliente && cliente.pedidos.length > 0 && (
                    <SeusPedidos
                        pedidos={cliente.pedidos}
                        aoRepetir={(anteriores) => {
                            const refeito = refazer(catalogo, anteriores);
                            setDeNovo(refeito);
                            setItens(refeito.itens);
                            if (refeito.itens.length > 0) setVendoPedido(true);
                        }}
                    />
                )}
                {categorias.length === 0 && <Vazio titulo="Nenhum produto disponível agora." />}
                {categorias.map((categoria) => (
                    <section
                        key={categoria.id}
                        id={`categoria-${categoria.id}`}
                        data-categoria={categoria.id}
                        aria-labelledby={`titulo-${categoria.id}`}
                        className="scroll-mt-16 pt-8"
                    >
                        <h2 id={`titulo-${categoria.id}`} className="placa text-secao">
                            {categoria.nome}
                        </h2>
                        <ul className="mt-2">
                            {produtos
                                .filter((produto) => produto.categoria_id === categoria.id)
                                .map((produto) => (
                                    <LinhaDoProduto
                                        key={produto.id}
                                        produto={produto}
                                        inclui={produto.combo ? incluiNoCombo(produto) : ''}
                                        quantidade={noPedido(produto)}
                                        aoEscolher={() => escolher(produto)}
                                    />
                                ))}
                        </ul>
                    </section>
                ))}
            </main>
            {quantidade > 0 && (
                <div className="fixed inset-x-0 bottom-0 z-20 mx-auto max-w-xl bg-papel px-4 pt-2 pb-[max(0.75rem,env(safe-area-inset-bottom))]">
                    <button
                        type="button"
                        onClick={() => setVendoPedido(true)}
                        className="pressiona flex min-h-14 w-full items-center justify-between gap-3 rounded-ui bg-mostarda px-4 text-sobre-mostarda"
                    >
                        <span key={quantidade} className="numeros animate-pulso font-semibold">
                            {quantidade} {quantidade === 1 ? 'item' : 'itens'} · {dinheiro(total)}
                        </span>
                        <span className="text-produto font-bold">Ver pedido</span>
                    </button>
                </div>
            )}
        </div>
    );
}

/** Uma linha da placa de preços: nome, pontilhado até o preço e o botão de pôr no pedido. */
function LinhaDoProduto({
    produto,
    inclui,
    quantidade,
    aoEscolher,
}: {
    produto: Produto;
    inclui: string;
    quantidade: number;
    aoEscolher: () => void;
}) {
    return (
        <li className="flex items-center gap-3 border-b border-linha py-4 last:border-b-0">
            {produto.foto_url && (
                <img
                    src={produto.foto_url}
                    alt=""
                    width={72}
                    height={72}
                    loading="lazy"
                    className="size-18 shrink-0 rounded-ui object-cover"
                />
            )}
            <div className="flex min-w-0 flex-1 flex-col gap-1">
                <p className="flex flex-wrap items-baseline gap-x-2">
                    <span className="text-produto font-bold">{produto.nome}</span>
                    <span aria-hidden="true" className="min-w-4 flex-1 border-b-2 border-dotted border-linha" />
                    <span className="placa text-preco">{dinheiro(produto.preco_centavos)}</span>
                </p>
                {produto.ingredientes && <p className="text-apoio text-chapa-suave">{produto.ingredientes}</p>}
                {inclui && <p className="text-apoio text-chapa-suave">Inclui {inclui}</p>}
            </div>
            <button
                type="button"
                aria-label={`Adicionar ${produto.nome}`}
                onClick={aoEscolher}
                className={`pressiona flex size-11 shrink-0 items-center justify-center rounded-ui border-[1.5px] border-chapa text-produto font-bold ${
                    quantidade > 0 ? 'bg-chapa text-papel' : 'bg-papel text-chapa hover:bg-balcao'
                }`}
            >
                {quantidade > 0 ? (
                    <span key={quantidade} className="numeros animate-pulso">
                        {quantidade}
                        <span className="sr-only"> no pedido</span>
                    </span>
                ) : (
                    <span aria-hidden="true" className="text-preco leading-none">
                        +
                    </span>
                )}
            </button>
        </li>
    );
}

/** Categorias presas no topo; a da parte da lista que está na tela fica marcada. */
function NavDeCategorias({ categorias }: { categorias: { id: number; nome: string }[] }) {
    const [ativa, setAtiva] = useState(categorias[0]?.id);
    const nav = useRef<HTMLElement>(null);

    useEffect(() => {
        const observador = new IntersectionObserver(
            (entradas) => {
                const visivel = entradas.find((entrada) => entrada.isIntersecting);
                if (visivel) setAtiva(Number((visivel.target as HTMLElement).dataset.categoria));
            },
            { rootMargin: '-64px 0px -70% 0px' },
        );
        document.querySelectorAll('[data-categoria]').forEach((secao) => observador.observe(secao));
        return () => observador.disconnect();
    }, [categorias]);

    useEffect(() => {
        const link = nav.current?.querySelector<HTMLElement>(`[data-link="${ativa}"]`);
        if (link && nav.current) nav.current.scrollTo({ left: link.offsetLeft - 16, behavior: 'smooth' });
    }, [ativa]);

    return (
        <nav
            ref={nav}
            aria-label="Categorias"
            className="sticky top-0 z-10 flex gap-6 overflow-x-auto border-b border-linha bg-papel px-4 [scrollbar-width:none]"
        >
            {categorias.map((categoria) => (
                <a
                    key={categoria.id}
                    data-link={categoria.id}
                    href={`#categoria-${categoria.id}`}
                    aria-current={ativa === categoria.id ? 'true' : undefined}
                    className="flex min-h-12 shrink-0 items-center border-b-[3px] border-transparent font-semibold whitespace-nowrap text-chapa-suave aria-[current]:border-chapa aria-[current]:text-chapa"
                >
                    {categoria.nome}
                </a>
            ))}
        </nav>
    );
}

/** Últimos pedidos da conta do cliente (D-124), em qualquer aparelho. */
function SeusPedidos({
    pedidos,
    aoRepetir,
}: {
    pedidos: ClienteDoCardapio['pedidos'];
    aoRepetir: (itens: ItemAnterior[]) => void;
}) {
    return (
        <section aria-labelledby="seus-pedidos" className="pt-6">
            <h2 id="seus-pedidos" className="placa text-secao">
                Seus pedidos
            </h2>
            <ul className="mt-2">
                {pedidos.map((pedido) => (
                    <li
                        key={pedido.numero}
                        className="flex items-center gap-3 border-b border-linha py-3 last:border-b-0"
                    >
                        <div className="flex min-w-0 flex-1 flex-col">
                            <p className="font-semibold">
                                {pedido.itens.map((item) => `${item.quantidade} ${item.nome}`).join(', ')}
                            </p>
                            <p className="numeros text-apoio text-chapa-suave">
                                {new Date(pedido.quando).toLocaleDateString('pt-BR')} ·{' '}
                                {dinheiro(pedido.total_centavos)}
                            </p>
                        </div>
                        <Botao onClick={() => aoRepetir(pedido.itens)}>Pedir de novo</Botao>
                    </li>
                ))}
            </ul>
        </section>
    );
}

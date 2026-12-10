import { Link, Head, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Impressora {
    id: number;
    nome: string;
    conexao: 'usb' | 'rede';
    endereco: string;
    largura_mm: 58 | 80;
}

type NomeDoPonto = 'caixa' | 'balcao' | 'cozinha';

interface Props {
    impressoras: Impressora[];
    pontos: { ponto: NomeDoPonto; impressora_id: number }[];
    documentos_ativos: string[];
    /** Documento que ainda não é gerado → em qual etapa chega (C-010). */
    documentos_futuros: Record<string, string>;
    estacoes: Estacao[];
    categorias: { id: number; nome: string; estacao_id: number | null }[];
    separar_por_estacao: boolean;
    agentes: { id: number; nome: string; ultimo_contato: string | null }[];
    segredo_do_agente: string;
}

interface Estacao {
    id: number;
    nome: string;
    impressora_id: number | null;
    padrao: boolean;
}

const PONTOS: [NomeDoPonto, string, string][] = [
    ['caixa', 'Caixa', 'Cupom fiscal, pagamento, fechamento, sangria, suprimento e Pix.'],
    ['balcao', 'Balcão', 'Ficha, retirada e pré-conta.'],
    ['cozinha', 'Cozinha', 'Comanda dos pedidos.'],
];

const DOCUMENTOS: [string, [string, string][]][] = [
    [
        'Caixa',
        [
            ['cupom_fiscal', 'Cupom fiscal'],
            ['pagamento', 'Comprovante de pagamento'],
            ['fechamento', 'Fechamento do caixa'],
            ['sangria', 'Sangria'],
            ['suprimento', 'Suprimento'],
        ],
    ],
    [
        'Balcão',
        [
            ['ficha', 'Ficha'],
            ['retirada', 'Retirada'],
            ['pre_conta', 'Pré-conta'],
        ],
    ],
];

const classeDoSelect =
    'min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo';

/** Cadastro e edição de uma impressora (H41 CA1). */
function FormularioDaImpressora({ impressora, aoTerminar }: { impressora?: Impressora; aoTerminar?: () => void }) {
    const formulario = useForm({
        nome: impressora?.nome ?? '',
        conexao: impressora?.conexao ?? 'usb',
        endereco: impressora?.endereco ?? '',
        largura_mm: String(impressora?.largura_mm ?? 80),
    });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({ ...dados, largura_mm: Number(dados.largura_mm) }));
        const opcoes = {
            preserveScroll: true,
            onSuccess: () => {
                if (!impressora) formulario.reset();
                aoTerminar?.();
            },
        };
        if (impressora) formulario.put(`/impressoras/${impressora.id}`, opcoes);
        else formulario.post('/impressoras', opcoes);
    };
    const rotulo = impressora ? `Editar ${impressora.nome}` : 'Nova impressora';

    return (
        <form onSubmit={salvar} aria-label={rotulo} className="flex flex-col gap-4">
            <FocoNoPrimeiroErro erros={formulario.errors} />
            <Campo
                rotulo="Nome"
                value={formulario.data.nome}
                onChange={(evento) => formulario.setData('nome', evento.target.value)}
                maxLength={60}
                autoComplete="off"
                placeholder="Ex.: Térmica do caixa"
                required
                erro={formulario.errors.nome}
            />
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 font-semibold">Conexão</legend>
                <div className="flex gap-2">
                    {(
                        [
                            ['usb', 'USB'],
                            ['rede', 'Rede'],
                        ] as const
                    ).map(([valor, nome]) => (
                        <label
                            key={valor}
                            className="flex min-h-11 flex-1 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-chapa-suave px-3 has-checked:border-chapa"
                        >
                            <input
                                type="radio"
                                name={`conexao-${impressora?.id ?? 'nova'}`}
                                checked={formulario.data.conexao === valor}
                                onChange={() => formulario.setData('conexao', valor)}
                                className="size-5 accent-(--color-chapa)"
                            />
                            {nome}
                        </label>
                    ))}
                </div>
                {formulario.errors.conexao && (
                    <p role="alert" className="text-apoio text-ketchup">
                        {formulario.errors.conexao}
                    </p>
                )}
            </fieldset>
            <Campo
                rotulo="Endereço"
                ajuda={
                    formulario.data.conexao === 'usb'
                        ? 'Onde o agente acha a impressora: /dev/usb/lp0 (Linux), COM3 (Bluetooth no Windows) ou \\\\localhost\\Termica (compartilhada no Windows).'
                        : 'IP da impressora na rede, ex.: 192.168.0.50 (porta 9100; outra porta com :9101).'
                }
                value={formulario.data.endereco}
                onChange={(evento) => formulario.setData('endereco', evento.target.value)}
                maxLength={120}
                autoComplete="off"
                spellCheck={false}
                required
                erro={formulario.errors.endereco}
            />
            <label className="flex flex-col gap-1">
                <span className="font-semibold">Largura do papel</span>
                <select
                    value={formulario.data.largura_mm}
                    onChange={(evento) => formulario.setData('largura_mm', evento.target.value)}
                    className={classeDoSelect}
                >
                    <option value="80">80 mm</option>
                    <option value="58">58 mm</option>
                </select>
                {formulario.errors.largura_mm && (
                    <span role="alert" className="text-apoio text-ketchup">
                        {formulario.errors.largura_mm}
                    </span>
                )}
            </label>
            <div className="flex gap-2">
                <Botao type="submit" variante="principal" disabled={formulario.processing}>
                    {impressora ? 'Salvar impressora' : 'Cadastrar impressora'}
                </Botao>
                {aoTerminar && <Botao onClick={aoTerminar}>Cancelar</Botao>}
            </div>
        </form>
    );
}

/** Uma impressora por ponto (H41 CA2). */
function Pontos({ impressoras, pontos }: Props) {
    const atual = (ponto: NomeDoPonto) => String(pontos.find((outro) => outro.ponto === ponto)?.impressora_id ?? '');
    const formulario = useForm({ caixa: atual('caixa'), balcao: atual('balcao'), cozinha: atual('cozinha') });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            caixa: dados.caixa ? Number(dados.caixa) : null,
            balcao: dados.balcao ? Number(dados.balcao) : null,
            cozinha: dados.cozinha ? Number(dados.cozinha) : null,
        }));
        formulario.put('/pontos-de-impressao', { preserveScroll: true });
    };
    return (
        <form onSubmit={salvar} aria-label="Pontos de impressão" className="flex flex-col gap-4">
            <h2 className="text-produto font-bold">Pontos de impressão</h2>
            {PONTOS.map(([ponto, nome, ajuda]) => (
                <label key={ponto} className="flex flex-col gap-1">
                    <span className="font-semibold">{nome}</span>
                    <select
                        value={formulario.data[ponto]}
                        onChange={(evento) => formulario.setData(ponto, evento.target.value)}
                        className={classeDoSelect}
                    >
                        <option value="">Sem impressora</option>
                        {impressoras.map((impressora) => (
                            <option key={impressora.id} value={impressora.id}>
                                {impressora.nome}
                            </option>
                        ))}
                    </select>
                    <span className="text-apoio text-chapa-suave">{ajuda}</span>
                    {(formulario.errors as Record<string, string>)[ponto] && (
                        <span role="alert" className="text-apoio text-ketchup">
                            {(formulario.errors as Record<string, string>)[ponto]}
                        </span>
                    )}
                </label>
            ))}
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                Salvar pontos
            </Botao>
        </form>
    );
}

/** Cada documento do caixa e do balcão liga e desliga sozinho (H42). */
function DocumentosAtivos({ ativos, futuros }: { ativos: string[]; futuros: Record<string, string> }) {
    const formulario = useForm({ documentos: ativos.filter((documento) => !(documento in futuros)) });
    const alternar = (documento: string, marcado: boolean) =>
        formulario.setData(
            'documentos',
            marcado
                ? [...formulario.data.documentos, documento]
                : formulario.data.documentos.filter((outro) => outro !== documento),
        );
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put('/documentos-ativos', { preserveScroll: true });
    };
    return (
        <form onSubmit={salvar} aria-label="Documentos impressos" className="flex flex-col gap-4">
            <h2 className="text-produto font-bold">Documentos impressos</h2>
            <p className="text-apoio text-chapa-suave">
                Só o documento marcado sai na impressora do ponto. A comanda da cozinha sai sempre.
            </p>
            {DOCUMENTOS.map(([ponto, documentos]) => (
                <fieldset key={ponto} className="flex flex-col gap-2">
                    <legend className="mb-1 font-semibold">{ponto}</legend>
                    {documentos.map(([documento, nome]) =>
                        futuros[documento] ? (
                            <div key={documento} className="flex min-h-11 flex-col justify-center text-chapa-suave">
                                <label className="flex items-center gap-3">
                                    <input
                                        type="checkbox"
                                        disabled
                                        checked={false}
                                        aria-describedby={`quando-${documento}`}
                                        className="size-5"
                                    />
                                    {nome}
                                </label>
                                <p id={`quando-${documento}`} className="pl-8 text-apoio">
                                    {futuros[documento]}
                                </p>
                            </div>
                        ) : (
                            <label key={documento} className="flex min-h-11 cursor-pointer items-center gap-3">
                                <input
                                    type="checkbox"
                                    checked={formulario.data.documentos.includes(documento)}
                                    onChange={(evento) => alternar(documento, evento.target.checked)}
                                    className="size-5 accent-(--color-chapa)"
                                />
                                {nome}
                            </label>
                        ),
                    )}
                </fieldset>
            ))}
            {formulario.errors.documentos && (
                <p role="alert" className="text-apoio text-ketchup">
                    {formulario.errors.documentos}
                </p>
            )}
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                Salvar documentos
            </Botao>
        </form>
    );
}

/** Cadastro e edição de uma estação da cozinha (H43). */
function FormularioDaEstacao({ estacao, impressoras }: { estacao?: Estacao; impressoras: Impressora[] }) {
    const formulario = useForm({
        nome: estacao?.nome ?? '',
        impressora_id: String(estacao?.impressora_id ?? ''),
        padrao: estacao?.padrao ?? false,
    });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            ...dados,
            impressora_id: dados.impressora_id ? Number(dados.impressora_id) : null,
        }));
        const opcoes = { preserveScroll: true, onSuccess: () => !estacao && formulario.reset() };
        if (estacao) formulario.put(`/estacoes/${estacao.id}`, opcoes);
        else formulario.post('/estacoes', opcoes);
    };
    const rotulo = estacao ? `Estação ${estacao.nome}` : 'Nova estação';
    return (
        <form onSubmit={salvar} aria-label={rotulo} className="flex flex-col gap-3 rounded-ui bg-papel p-4">
            <Campo
                rotulo="Nome da estação"
                value={formulario.data.nome}
                onChange={(evento) => formulario.setData('nome', evento.target.value)}
                maxLength={40}
                autoComplete="off"
                placeholder="Ex.: Chapa"
                required
                erro={formulario.errors.nome}
            />
            <label className="flex flex-col gap-1">
                <span className="font-semibold">Impressora da estação</span>
                <select
                    value={formulario.data.impressora_id}
                    onChange={(evento) => formulario.setData('impressora_id', evento.target.value)}
                    className={classeDoSelect}
                >
                    <option value="">Sem impressora (a comanda espera na fila)</option>
                    {impressoras.map((impressora) => (
                        <option key={impressora.id} value={impressora.id}>
                            {impressora.nome}
                        </option>
                    ))}
                </select>
                {formulario.errors.impressora_id && (
                    <span role="alert" className="text-apoio text-ketchup">
                        {formulario.errors.impressora_id}
                    </span>
                )}
            </label>
            <label className="flex min-h-11 cursor-pointer items-center gap-3">
                <input
                    type="checkbox"
                    checked={formulario.data.padrao}
                    onChange={(evento) => formulario.setData('padrao', evento.target.checked)}
                    className="size-5 accent-(--color-chapa)"
                />
                Estação padrão (recebe as categorias sem estação)
            </label>
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                {estacao ? 'Salvar estação' : 'Cadastrar estação'}
            </Botao>
        </form>
    );
}

/** Separação ligada ou não, estações e a estação de cada categoria (H43, RF-07). */
function CozinhaPorEstacao({ impressoras, estacoes, categorias, separar_por_estacao }: Props) {
    const separacao = useForm({ separar: separar_por_estacao });
    const salvarSeparacao = (evento: FormEvent) => {
        evento.preventDefault();
        separacao.put('/separacao-por-estacao', { preserveScroll: true });
    };
    const ligarCategoria = (categoria: number, estacao: string) =>
        router.put(
            `/categorias/${categoria}/estacao`,
            { estacao_id: estacao ? Number(estacao) : null },
            { preserveScroll: true },
        );
    return (
        <section
            aria-labelledby="cozinha-por-estacao"
            className="grid grid-cols-1 gap-x-8 gap-y-4 lg:col-span-2 lg:grid-cols-2"
        >
            <h2 id="cozinha-por-estacao" className="text-produto font-bold lg:col-span-2">
                Cozinha por estação
            </h2>
            <form
                onSubmit={salvarSeparacao}
                aria-label="Separação por estação"
                className="flex flex-col gap-2 self-start"
            >
                <label className="flex min-h-11 cursor-pointer items-center gap-3">
                    <input
                        type="checkbox"
                        checked={separacao.data.separar}
                        onChange={(evento) => separacao.setData('separar', evento.target.checked)}
                        className="size-5 accent-(--color-chapa)"
                    />
                    Separar a comanda por estação
                </label>
                <p className="text-apoio text-chapa-suave">
                    Desligada, sai uma comanda única no ponto da cozinha. Ligada, cada estação recebe só os itens das
                    suas categorias.
                </p>
                {separacao.errors.separar && (
                    <p role="alert" className="text-apoio text-ketchup">
                        {separacao.errors.separar}
                    </p>
                )}
                <Botao type="submit" className="self-start" disabled={separacao.processing}>
                    Salvar separação
                </Botao>
            </form>
            <div className="flex flex-col gap-4">
                {estacoes.map((estacao) => (
                    <FormularioDaEstacao
                        key={`${estacao.id}-${estacao.nome}-${estacao.impressora_id}-${estacao.padrao}`}
                        estacao={estacao}
                        impressoras={impressoras}
                    />
                ))}
                <FormularioDaEstacao impressoras={impressoras} />
                {estacoes.length > 0 && (
                    <div className="flex flex-col gap-2">
                        <h3 className="font-semibold">Estação de cada categoria</h3>
                        {categorias.map((categoria) => (
                            <label key={categoria.id} className="flex items-center justify-between gap-3">
                                <span>{categoria.nome}</span>
                                <select
                                    aria-label={`Estação de ${categoria.nome}`}
                                    value={String(categoria.estacao_id ?? '')}
                                    onChange={(evento) => ligarCategoria(categoria.id, evento.target.value)}
                                    className={classeDoSelect}
                                >
                                    <option value="">Estação padrão</option>
                                    {estacoes.map((estacao) => (
                                        <option key={estacao.id} value={estacao.id}>
                                            {estacao.nome}
                                        </option>
                                    ))}
                                </select>
                            </label>
                        ))}
                    </div>
                )}
            </div>
        </section>
    );
}

/** Um agente ativo, com a revogação confirmada antes (H44 CA2). */
function LinhaDoAgente({ agente }: { agente: Props['agentes'][number] }) {
    const [revogando, setRevogando] = useState(false);
    return (
        <li className="flex items-center justify-between gap-3 rounded-ui bg-papel p-4">
            <span className="flex flex-col">
                <span className="font-semibold">{agente.nome}</span>
                <span className="text-apoio text-chapa-suave">
                    {agente.ultimo_contato
                        ? `Último contato: ${agente.ultimo_contato}`
                        : 'Ainda não buscou documentos.'}
                </span>
            </span>
            <Botao aria-label={`Revogar ${agente.nome}`} onClick={() => setRevogando(true)}>
                Revogar
            </Botao>
            <Confirmacao
                aberta={revogando}
                aoMudar={setRevogando}
                titulo={`Revogar o agente ${agente.nome}?`}
                confirmar="Revogar agente"
                cancelar="Manter agente"
                aoConfirmar={() => {
                    setRevogando(false);
                    router.delete(`/agentes/${agente.id}`, { preserveScroll: true });
                }}
            >
                O computador para de imprimir na hora. Para voltar, gere um novo código.
            </Confirmacao>
        </li>
    );
}

/** Pareamento do programa de impressão do caixa (H44 CA1). */
function ProgramaDeImpressao({ agentes, segredo }: { agentes: Props['agentes']; segredo: string }) {
    const codigo = usePage().flash.codigo_pareamento;
    const formulario = useForm({ nome: '' });
    const gerar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.post('/codigos-de-pareamento', { preserveScroll: true, onSuccess: () => formulario.reset() });
    };
    return (
        <section aria-labelledby="programa-de-impressao" className="flex flex-col gap-4">
            <h2 id="programa-de-impressao" className="text-produto font-bold">
                Programa de impressão
            </h2>
            {agentes.length > 0 && (
                <ul className="flex flex-col gap-3">
                    {agentes.map((agente) => (
                        <LinhaDoAgente key={agente.id} agente={agente} />
                    ))}
                </ul>
            )}
            {agentes.length > 0 && (
                <div className="flex flex-col gap-1 rounded-ui bg-papel p-4">
                    <span className="font-semibold">Impressão sem internet</span>
                    <span className="text-apoio text-chapa-suave">
                        No programa de impressão do caixa, informe este segredo em LANCHEIRO_SEGREDO_LOCAL. Sem
                        servidor, o PDV desse computador manda a comanda direto para ele.
                    </span>
                    <code aria-label="Segredo da impressão sem internet" className="font-bold break-all select-all">
                        {segredo}
                    </code>
                </div>
            )}
            {codigo && (
                <div role="status" className="flex flex-col gap-1 rounded-ui bg-papel p-4">
                    <span className="font-semibold">Código de pareamento</span>
                    <code className="text-produto font-bold break-all select-all">{codigo}</code>
                    <span className="text-apoio text-chapa-suave">
                        Vale por 15 minutos e uma vez só. Informe no programa de impressão do computador.
                    </span>
                </div>
            )}
            <form
                onSubmit={gerar}
                aria-label="Ligar um computador"
                className="flex flex-col gap-3 rounded-ui bg-papel p-4"
            >
                <Campo
                    rotulo="Nome do computador"
                    value={formulario.data.nome}
                    onChange={(evento) => formulario.setData('nome', evento.target.value)}
                    maxLength={80}
                    autoComplete="off"
                    placeholder="Ex.: Caixa 1"
                    required
                    erro={formulario.errors.nome}
                />
                <Botao type="submit" className="self-start" disabled={formulario.processing}>
                    Gerar código de pareamento
                </Botao>
            </form>
        </section>
    );
}

export default function Impressoras(props: Props) {
    const { impressoras, pontos, documentos_ativos } = props;
    const [editando, setEditando] = useState<number | null>(null);
    return (
        <>
            <Head title="Impressoras" />
            <CabecalhoPagina
                titulo="Impressoras"
                apoio="Térmicas de 58 ou 80 mm. Mudar aqui não mexe na configuração geral da loja."
            />
            <p className="mb-6">
                <Link href="/impressoras/teste-bluetooth" className="underline underline-offset-4">
                    Testar impressora Bluetooth deste aparelho
                </Link>
            </p>
            <div className="grid max-w-5xl grid-cols-1 gap-8 lg:grid-cols-2">
                <div className="flex flex-col gap-8 self-start">
                    <section aria-labelledby="impressoras-da-loja" className="flex flex-col gap-4">
                        <h2 id="impressoras-da-loja" className="text-produto font-bold">
                            Impressoras da loja
                        </h2>
                        {impressoras.length === 0 ? (
                            <Vazio titulo="Nenhuma impressora cadastrada.">
                                Cadastre a térmica do caixa e a da cozinha para ligar cada uma ao seu ponto.
                            </Vazio>
                        ) : (
                            <ul className="flex flex-col gap-3">
                                {impressoras.map((impressora) =>
                                    editando === impressora.id ? (
                                        <li key={impressora.id} className="rounded-ui bg-papel p-4">
                                            <FormularioDaImpressora
                                                impressora={impressora}
                                                aoTerminar={() => setEditando(null)}
                                            />
                                        </li>
                                    ) : (
                                        <li
                                            key={impressora.id}
                                            className="flex items-center justify-between gap-3 rounded-ui bg-papel p-4"
                                        >
                                            <span className="flex min-w-0 flex-col">
                                                <span className="font-semibold">{impressora.nome}</span>
                                                <span className="text-apoio break-all text-chapa-suave">
                                                    {impressora.conexao === 'usb' ? 'USB' : 'Rede'},{' '}
                                                    {impressora.endereco}, {impressora.largura_mm} mm
                                                </span>
                                            </span>
                                            <Botao
                                                aria-label={`Editar ${impressora.nome}`}
                                                onClick={() => setEditando(impressora.id)}
                                            >
                                                Editar
                                            </Botao>
                                        </li>
                                    ),
                                )}
                            </ul>
                        )}
                        <div className="rounded-ui bg-papel p-4">
                            <FormularioDaImpressora />
                        </div>
                    </section>
                    <ProgramaDeImpressao agentes={props.agentes} segredo={props.segredo_do_agente} />
                </div>
                <div className="flex flex-col gap-8 self-start">
                    <section className="rounded-ui bg-papel p-4">
                        <Pontos key={JSON.stringify(pontos)} {...props} />
                    </section>
                    <section className="rounded-ui bg-papel p-4">
                        <DocumentosAtivos
                            key={documentos_ativos.join()}
                            ativos={documentos_ativos}
                            futuros={props.documentos_futuros}
                        />
                    </section>
                </div>
                <CozinhaPorEstacao key={String(props.separar_por_estacao)} {...props} />
            </div>
        </>
    );
}

Impressoras.layout = naRetaguarda;

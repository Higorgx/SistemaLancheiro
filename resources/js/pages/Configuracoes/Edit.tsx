import { Form, Head, router, useForm } from '@inertiajs/react';
import { useEffect, useState, type FormEvent } from 'react';

import { EnderecoDaLoja, type EnderecoDaLoja as Endereco } from '@/components/endereco-da-loja';
import { Confirmacao } from '@/components/retorno';
import { Aviso, Botao, CabecalhoPagina, Campo, classesDeBotao, FocoNoPrimeiroErro } from '@/components/ui';
import { reduzir } from '@/imagem';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { MODELOS } from '@/pages/Cadastro/Create';
import { AberturaDaLoja, type Horario } from '@/components/abertura-da-loja';

// Os mesmos campos de `Modulos` em src/models/configuracao.rs.
const MODULOS = {
    mesa: 'Mesas',
    delivery: 'Entrega',
    link: 'Pedido por link',
    cardapio: 'Cardápio digital',
    whatsapp: 'WhatsApp',
    pix: 'Pix',
    impressao: 'Impressão',
    fiscal: 'Nota fiscal',
    cozinha_por_estacao: 'Cozinha por estação',
    perfis_personalizados: 'Perfis personalizados',
} as const;

type Modulos = Record<keyof typeof MODULOS, boolean>;

interface Props {
    nome: string;
    telefone: string | null;
    modelo: string;
    modulos: Modulos;
    /** Módulos que o plano, uma exceção ou a plataforma bloqueiam, com o motivo (H152). */
    bloqueios: Partial<Record<keyof Modulos, string>>;
    imagens: { logo: string | null; banner: string | null };
    endereco: Endereco | null;
    localizada: boolean;
    /** Porcentagem da taxa de serviço da mesa (H125). */
    taxa_de_servico: number;
    /** Abertura da loja (H180). */
    abertura: 'automatica' | 'manual';
    horarios: Horario[];
}

/** Taxa de serviço da mesa (H125): o dono liga e escolhe a porcentagem; zero desliga. */
function TaxaDeServico({ percentual }: { percentual: number }) {
    return (
        <Form
            action="/configuracoes/taxa-de-servico"
            method="put"
            options={{ preserveScroll: true }}
            transform={(dados) => ({ percentual: Number(String(dados.percentual).replace(',', '.')) || 0 })}
            aria-label="Taxa de serviço"
            className="mt-8 flex max-w-xl flex-col gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <Campo
                        rotulo="Taxa de serviço (%)"
                        name="percentual"
                        inputMode="decimal"
                        defaultValue={String(percentual).replace('.', ',')}
                        ajuda="Cobrada nas mesas. Zero desliga. Opcional para o cliente: o garçom tira da conta se ele não aceitar. Acima de 10% pode ser tributada."
                        erro={errors.percentual}
                        className="max-w-xs"
                    />
                    <Botao type="submit" className="self-start" disabled={processing}>
                        {processing ? 'Salvando…' : 'Salvar taxa'}
                    </Botao>
                </>
            )}
        </Form>
    );
}

/** Logo ou banner: mostra o atual e troca ou remove (o cardápio digital abre com eles). */
function ImagemDaLoja({
    tipo,
    atual,
    titulo,
    ajuda,
}: {
    tipo: 'logo' | 'banner';
    atual: string | null;
    titulo: string;
    ajuda: string;
}) {
    const [enviando, setEnviando] = useState(false);
    const [erro, setErro] = useState<string | null>(null);

    const enviar = async (arquivo: File | undefined) => {
        if (!arquivo) return;
        setErro(null);
        setEnviando(true);
        const imagem = await reduzir(arquivo, tipo === 'logo' ? 512 : 1600).catch(() => arquivo);
        router.post(
            `/configuracoes/imagens/${tipo}`,
            { imagem },
            {
                forceFormData: true,
                preserveScroll: true,
                onError: (erros) => setErro(erros.imagem ?? 'Não foi possível salvar a imagem.'),
                onFinish: () => setEnviando(false),
            },
        );
    };

    return (
        <div className="flex flex-col gap-2">
            <h3 className="font-semibold">{titulo}</h3>
            <p className="text-apoio text-chapa-suave">{ajuda}</p>
            {atual && (
                <img
                    src={atual}
                    alt={`${titulo} atual`}
                    className={
                        tipo === 'logo'
                            ? 'size-24 rounded-ui border border-linha object-cover'
                            : 'aspect-[16/7] w-full max-w-md rounded-ui object-cover'
                    }
                />
            )}
            <div className="flex flex-wrap gap-3">
                <label
                    className={`${classesDeBotao()} cursor-pointer has-[:disabled]:opacity-60 has-[:focus-visible]:outline-3 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-azulejo`}
                >
                    {enviando
                        ? 'Enviando…'
                        : atual
                          ? `Trocar ${titulo.toLowerCase()}`
                          : `Escolher ${titulo.toLowerCase()}`}
                    <input
                        type="file"
                        accept="image/jpeg,image/png,image/webp"
                        className="sr-only"
                        disabled={enviando}
                        onChange={(evento) => {
                            void enviar(evento.target.files?.[0]);
                            evento.target.value = '';
                        }}
                    />
                </label>
                {atual && (
                    <Botao
                        variante="destrutivo"
                        disabled={enviando}
                        onClick={() => router.delete(`/configuracoes/imagens/${tipo}`, { preserveScroll: true })}
                    >
                        Remover {titulo.toLowerCase()}
                    </Botao>
                )}
            </div>
            {erro && (
                <p role="alert" className="text-apoio text-ketchup">
                    {erro}
                </p>
            )}
        </div>
    );
}

export default function Configuracoes({
    nome,
    telefone,
    modelo,
    modulos,
    bloqueios,
    imagens,
    endereco,
    localizada,
    taxa_de_servico,
    abertura,
    horarios,
}: Props) {
    const formulario = useForm({ nome, telefone: telefone ?? '', modulos });
    const [novoModelo, setNovoModelo] = useState(modelo);
    const [confirmando, setConfirmando] = useState(false);
    const [aplicando, setAplicando] = useState(false);
    const [erroDoModelo, setErroDoModelo] = useState<string | null>(null);
    const alterado = formulario.isDirty;
    const erroDosModulos = Object.entries(formulario.errors).find(([campo]) => campo.startsWith('modulos'))?.[1];

    // Sair com alteração não salva pede confirmação (docs/design.md, 14).
    useEffect(() => {
        if (!alterado) return;
        const aoFechar = (evento: BeforeUnloadEvent) => evento.preventDefault();
        window.addEventListener('beforeunload', aoFechar);
        const pararDeOuvir = router.on('before', (evento) => {
            if (evento.detail.visit.method !== 'get') return;
            if (!window.confirm('Sair sem salvar as configurações?')) evento.preventDefault();
        });
        return () => {
            window.removeEventListener('beforeunload', aoFechar);
            pararDeOuvir();
        };
    }, [alterado]);
    const nomeDoModelo = (valor: string) => MODELOS.find((item) => item.valor === valor)?.nome ?? valor;

    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put('/configuracoes', {
            preserveScroll: true,
            onSuccess: () => formulario.setDefaults(),
        });
    };

    const aplicar = () => {
        setConfirmando(false);
        setErroDoModelo(null);
        router.post(
            '/configuracoes/modelo',
            { modelo: novoModelo },
            {
                preserveScroll: true,
                onStart: () => setAplicando(true),
                onFinish: () => setAplicando(false),
                // O formulário guarda os módulos de antes; o modelo acabou de trocá-los.
                onSuccess: (pagina) => {
                    const { modulos: novos } = pagina.props as unknown as Props;
                    formulario.setDefaults('modulos', novos);
                    formulario.setData('modulos', novos);
                },
                onError: (erros) => setErroDoModelo(erros.modelo ?? 'Não deu para aplicar o modelo. Tente de novo.'),
            },
        );
    };

    return (
        <>
            <Head title="Configurações" />
            <CabecalhoPagina titulo="Configurações" />
            <form onSubmit={salvar} className="flex max-w-xl flex-col gap-5">
                <FocoNoPrimeiroErro erros={formulario.errors} />
                <Campo
                    rotulo="Nome da loja"
                    name="nome"
                    autoComplete="organization"
                    maxLength={120}
                    required
                    value={formulario.data.nome}
                    onChange={(evento) => formulario.setData('nome', evento.target.value)}
                    erro={formulario.errors.nome}
                />
                <Campo
                    rotulo="Telefone"
                    name="telefone"
                    type="tel"
                    autoComplete="tel"
                    maxLength={20}
                    value={formulario.data.telefone}
                    onChange={(evento) => formulario.setData('telefone', evento.target.value)}
                    erro={formulario.errors.telefone}
                />
                <fieldset className="flex flex-col gap-2">
                    <legend className="mb-2 font-semibold">Módulos ligados</legend>
                    <div className="grid gap-2 sm:grid-cols-2">
                        {(Object.keys(MODULOS) as (keyof Modulos)[]).map((chave) => (
                            <label
                                key={chave}
                                className="flex min-h-12 cursor-pointer items-center gap-3 has-disabled:cursor-not-allowed"
                            >
                                <input
                                    type="checkbox"
                                    name={`modulos.${chave}`}
                                    disabled={Boolean(bloqueios[chave])}
                                    aria-describedby={bloqueios[chave] ? `bloqueio-${chave}` : undefined}
                                    checked={formulario.data.modulos[chave] && !bloqueios[chave]}
                                    onChange={(evento) =>
                                        formulario.setData('modulos', {
                                            ...formulario.data.modulos,
                                            [chave]: evento.target.checked,
                                        })
                                    }
                                    className="size-5 accent-(--color-chapa)"
                                />
                                <span className="flex flex-col">
                                    {MODULOS[chave]}
                                    {bloqueios[chave] && (
                                        <span id={`bloqueio-${chave}`} className="text-apoio text-chapa-suave">
                                            {bloqueios[chave]}
                                        </span>
                                    )}
                                </span>
                            </label>
                        ))}
                    </div>
                    {erroDosModulos && (
                        <p role="alert" className="text-apoio text-ketchup">
                            {erroDosModulos}
                        </p>
                    )}
                </fieldset>
                <Botao type="submit" variante="principal" className="self-start" disabled={formulario.processing}>
                    {formulario.processing ? 'Salvando…' : 'Salvar configurações'}
                </Botao>
            </form>

            <Form
                action="/configuracoes/endereco"
                method="put"
                options={{ preserveScroll: true }}
                className="mt-8 flex max-w-xl flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <EnderecoDaLoja inicial={endereco} erros={errors} localizada={localizada} />
                        <Botao type="submit" className="self-start" disabled={processing}>
                            {processing ? 'Salvando…' : 'Salvar endereço'}
                        </Botao>
                    </>
                )}
            </Form>

            {modulos.cardapio && <AberturaDaLoja key={JSON.stringify(horarios)} modo={abertura} horarios={horarios} />}

            {modulos.mesa && <TaxaDeServico percentual={taxa_de_servico} />}

            <section aria-labelledby="cara-da-loja" className="mt-8 flex max-w-xl flex-col gap-5">
                <h2 id="cara-da-loja" className="text-produto font-bold">
                    Logo e banner
                </h2>
                <ImagemDaLoja
                    tipo="logo"
                    atual={imagens.logo}
                    titulo="Logo"
                    ajuda="Quadrada, como a foto de perfil da loja. Aparece no topo do cardápio."
                />
                <ImagemDaLoja
                    tipo="banner"
                    atual={imagens.banner}
                    titulo="Banner"
                    ajuda="Foto larga da loja ou do lanche mais pedido. Fica atrás do nome no cardápio."
                />
            </section>

            <section aria-labelledby="modelo-da-loja" className="flex max-w-xl flex-col gap-3">
                <h2 id="modelo-da-loja" className="text-produto font-bold">
                    Modelo da loja
                </h2>
                <p className="text-chapa-suave">
                    Agora: {nomeDoModelo(modelo)}. Aplicar um modelo volta os módulos ao padrão dele. Perfis, pessoas e
                    vendas não mudam.
                </p>
                <label className="flex flex-col gap-1">
                    <span className="font-semibold">Modelo</span>
                    <select
                        name="modelo"
                        value={novoModelo}
                        onChange={(evento) => setNovoModelo(evento.target.value)}
                        className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa transition-[border-color] duration-(--duracao-toque) ease-toque hover:border-chapa focus-visible:border-azulejo"
                    >
                        {MODELOS.map((item) => (
                            <option key={item.valor} value={item.valor}>
                                {item.nome}
                            </option>
                        ))}
                    </select>
                </label>
                {erroDoModelo && (
                    <Aviso tom="erro">
                        <p>{erroDoModelo}</p>
                    </Aviso>
                )}
                <Botao type="button" className="self-start" disabled={aplicando} onClick={() => setConfirmando(true)}>
                    {aplicando ? 'Aplicando…' : 'Aplicar modelo'}
                </Botao>
                <Confirmacao
                    aberta={confirmando}
                    aoMudar={setConfirmando}
                    titulo={`Aplicar o modelo ${nomeDoModelo(novoModelo)}?`}
                    confirmar="Aplicar modelo"
                    cancelar="Manter como está"
                    aoConfirmar={aplicar}
                >
                    Os módulos voltam ao padrão desse modelo. O que você ligou ou desligou à mão se perde.
                </Confirmacao>
            </section>
        </>
    );
}

Configuracoes.layout = naRetaguarda;

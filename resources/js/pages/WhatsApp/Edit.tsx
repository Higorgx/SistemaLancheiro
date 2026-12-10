import { Head, Link, router, useForm, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { QrCode } from '@/components/qr-code';
import { Aviso, Botao, CabecalhoPagina, Campo, classesDeBotao, Comanda } from '@/components/ui';
import { data, hora, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

type Modo = 'desligado' | 'manual' | 'link' | 'api' | 'qrcode';

interface Pendente {
    id: number;
    telefone: string;
    itens: { nome: string; quantidade: number }[];
    motivo: string;
    recebido_em: string;
}

interface Props {
    modo: Modo;
    modulo_ligado: boolean;
    mensagem: string;
    webhook: string;
    segredo: string;
    pendentes: Pendente[];
    estado: string;
    qr: string | null;
    servico_fora: boolean;
    aviso: string;
    resposta: { ligada: boolean; texto: string | null; fechada: string | null };
}

const ESTADOS: Record<string, string> = {
    conectado: 'Conectado',
    conectando: 'Conectando…',
    qrcode: 'Esperando a leitura do QR Code',
    reconectando: 'Reconectando…',
    desconectado: 'Desconectado',
};

/** Conexão por QR Code (H97): aviso com confirmação antes; QR e estado enquanto conecta. */
function ConexaoPorQrCode({
    modo,
    estado,
    qr,
    servico_fora,
    aviso,
}: Pick<Props, 'modo' | 'estado' | 'qr' | 'servico_fora' | 'aviso'>) {
    const [aceite, setAceite] = useState(false);
    const [enviando, setEnviando] = useState(false);
    const [erro, setErro] = useState<string | null>(null);
    const conectando = modo === 'qrcode' && estado !== 'conectado';
    const { start, stop } = usePoll(3_000, { only: ['estado', 'qr', 'servico_fora', 'auth'] }, { autoStart: false });
    useEffect(() => {
        if (conectando) start();
        else stop();
        return stop;
    }, [conectando, start, stop]);
    const opcoes = {
        preserveScroll: true,
        onStart: () => setEnviando(true),
        onFinish: () => setEnviando(false),
        onError: (erros: Record<string, string>) => setErro(erros.aceite ?? null),
    };

    if (modo !== 'qrcode') {
        return (
            <div className="flex flex-col gap-3">
                <Aviso tom="erro">
                    <p>{aviso}</p>
                </Aviso>
                <label className="flex min-h-11 items-center gap-2">
                    <input type="checkbox" checked={aceite} onChange={(evento) => setAceite(evento.target.checked)} />
                    Li o aviso e quero conectar mesmo assim
                </label>
                {erro && <p className="text-ketchup">{erro}</p>}
                <Botao
                    variante="principal"
                    className="self-start"
                    disabled={!aceite || enviando}
                    onClick={() => router.post('/whatsapp/conexao', { aceite }, opcoes)}
                >
                    Conectar por QR Code
                </Botao>
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-3">
            <p>
                Estado: <strong data-estado={estado}>{ESTADOS[estado] ?? estado}</strong>
            </p>
            {servico_fora && (
                <Aviso tom="erro">
                    <p>
                        O serviço de WhatsApp não respondeu. Os pedidos seguem normalmente; tente de novo em instantes.
                    </p>
                </Aviso>
            )}
            {qr && (
                <>
                    <p>No celular da loja, abra o WhatsApp, vá em Aparelhos conectados e leia o código.</p>
                    <QrCode texto={qr} rotulo="QR Code para conectar o WhatsApp" />
                </>
            )}
            <Botao
                variante="destrutivo"
                className="self-start"
                disabled={enviando}
                onClick={() => router.delete('/whatsapp/conexao', opcoes)}
            >
                Desconectar
            </Botao>
        </div>
    );
}

const MODOS: { valor: Modo; nome: string; apoio: string }[] = [
    { valor: 'desligado', nome: 'Desligado', apoio: 'A loja não recebe pedido pelo WhatsApp.' },
    { valor: 'manual', nome: 'Manual', apoio: 'O operador lê a conversa e lança no PDV como pedido do WhatsApp.' },
    {
        valor: 'link',
        nome: 'Link do cardápio',
        apoio: 'Mande a mensagem pronta; o cliente pede pelo cardápio digital.',
    },
    { valor: 'api', nome: 'API oficial', apoio: 'A integração homologada responde o cliente com o link do cardápio.' },
];

/** Trechos que o servidor troca na hora de responder (src/whatsapp.rs). */
const TROCAS = [
    { chave: '{loja}', nome: 'Nome da loja' },
    { chave: '{cliente}', nome: 'Nome do cliente' },
    { chave: '{quando}', nome: 'Hora que abre', soFechada: true },
];

function Trocas({ fechada, aoEscolher }: { fechada?: boolean; aoEscolher: (chave: string) => void }) {
    return (
        <div className="flex flex-wrap gap-2" role="group" aria-label="Colocar no texto">
            {TROCAS.filter((troca) => fechada || !troca.soFechada).map((troca) => (
                <Botao key={troca.chave} onClick={() => aoEscolher(troca.chave)}>
                    + {troca.nome}
                </Botao>
            ))}
        </div>
    );
}

/** Resposta automática com o link do cardápio (H98 CA1): uma por número a cada 12 horas. */
function RespostaAutomatica({ resposta }: { resposta: Props['resposta'] }) {
    const formulario = useForm({
        ligada: resposta.ligada,
        texto: resposta.texto ?? '',
        fechada: resposta.fechada ?? '',
    });
    const incluir = (campo: 'texto' | 'fechada', chave: string) =>
        formulario.setData(campo, `${formulario.data[campo]} ${chave}`.trimStart().slice(0, 300));
    return (
        <form
            className="flex flex-col gap-3"
            onSubmit={(evento) => {
                evento.preventDefault();
                formulario.put('/whatsapp/resposta', { preserveScroll: true });
            }}
        >
            <label className="flex min-h-11 items-center gap-2">
                <input
                    type="checkbox"
                    checked={formulario.data.ligada}
                    onChange={(evento) => formulario.setData('ligada', evento.target.checked)}
                />
                Responder sozinho com o link do cardápio
            </label>
            <Campo
                rotulo="Texto antes do link"
                value={formulario.data.texto}
                onChange={(evento) => formulario.setData('texto', evento.target.value)}
                placeholder="Exemplo: Olá, {cliente}! Faça seu pedido no cardápio da {loja}:"
                ajuda="Em branco, vai “Olá! Faça seu pedido pelo nosso cardápio:”. O link vai no fim."
                maxLength={300}
                erro={formulario.errors.texto}
            />
            <Trocas aoEscolher={(chave) => incluir('texto', chave)} />
            <Campo
                rotulo="Texto com a loja fechada"
                value={formulario.data.fechada}
                onChange={(evento) => formulario.setData('fechada', evento.target.value)}
                placeholder="Exemplo: Olá! A {loja} abre {quando}. Já dá para ver o cardápio:"
                ajuda="Em branco, vai “Olá! Estamos fechados agora. Abrimos hoje às 18:00, mas você já pode olhar nosso cardápio:”. O link e o horário da semana vão no fim."
                maxLength={300}
                erro={formulario.errors.fechada}
            />
            <Trocas fechada aoEscolher={(chave) => incluir('fechada', chave)} />
            <p className="text-apoio text-chapa-suave">
                Na mensagem, {'{loja}'} vira o nome da loja, {'{cliente}'} vira o primeiro nome do cliente no WhatsApp e{' '}
                {'{quando}'} vira a hora que a loja abre, como “hoje às 18:00”.
            </p>
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                Salvar resposta automática
            </Botao>
        </form>
    );
}

/** Modo de WhatsApp da loja (H74, RF-17 CA1 a CA4). */
export default function WhatsApp({
    modo,
    modulo_ligado,
    mensagem,
    webhook,
    segredo,
    pendentes,
    resposta,
    ...conexao
}: Props) {
    const [enviando, setEnviando] = useState(false);
    const [copiada, setCopiada] = useState(false);
    const mudar = (novo: Modo) =>
        router.put(
            '/whatsapp',
            { modo: novo },
            { preserveScroll: true, onStart: () => setEnviando(true), onFinish: () => setEnviando(false) },
        );
    const copiar = async () => {
        await navigator.clipboard.writeText(mensagem);
        setCopiada(true);
    };

    return (
        <>
            <Head title="WhatsApp" />
            <CabecalhoPagina titulo="WhatsApp" apoio="Como a loja recebe pedido pela conversa." />
            <div className="flex max-w-xl flex-col gap-8">
                {!modulo_ligado && (
                    <Aviso tom="erro">
                        <p>O módulo WhatsApp está desligado na configuração da loja. Ligue o módulo para usar.</p>
                    </Aviso>
                )}
                <fieldset className="flex flex-col gap-2" disabled={enviando}>
                    <legend className="mb-2 font-semibold">Modo</legend>
                    {MODOS.map((opcao) => (
                        <label key={opcao.valor} className="flex min-h-11 items-start gap-2">
                            <input
                                type="radio"
                                name="modo"
                                className="mt-1.5"
                                checked={modo === opcao.valor}
                                onChange={() => mudar(opcao.valor)}
                            />
                            <span className="flex flex-col">
                                <span>{opcao.nome}</span>
                                <span className="text-chapa-suave">{opcao.apoio}</span>
                            </span>
                        </label>
                    ))}
                </fieldset>

                <section aria-labelledby="qrcode" className="flex flex-col gap-3">
                    <h2 id="qrcode" className="placa text-secao">
                        Conexão por QR Code
                    </h2>
                    <ConexaoPorQrCode modo={modo} {...conexao} />
                </section>

                {(modo === 'api' || modo === 'qrcode') && (
                    <section aria-labelledby="resposta" className="flex flex-col gap-3">
                        <h2 id="resposta" className="placa text-secao">
                            Resposta automática
                        </h2>
                        <RespostaAutomatica resposta={resposta} />
                        <p className="text-chapa-suave">
                            O cliente também recebe sozinho os avisos do próprio pedido: confirmado, saiu para entrega e
                            pronto para retirada.
                        </p>
                    </section>
                )}

                {modo !== 'desligado' && (
                    <section aria-labelledby="mensagem" className="flex flex-col gap-2">
                        <h2 id="mensagem" className="placa text-secao">
                            Mensagem pronta
                        </h2>
                        <p className="rounded-ui border border-linha bg-balcao p-3 break-words">{mensagem}</p>
                        <Botao className="self-start" onClick={copiar}>
                            {copiada ? 'Mensagem copiada' : 'Copiar mensagem'}
                        </Botao>
                    </section>
                )}

                {modo === 'api' && (
                    <section aria-labelledby="integracao" className="flex flex-col gap-2">
                        <h2 id="integracao" className="placa text-secao">
                            Integração
                        </h2>
                        <p className="flex flex-col gap-1">
                            <span className="font-semibold">Endereço do webhook</span>
                            <code className="break-all">{webhook}</code>
                        </p>
                        <p className="flex flex-col gap-1">
                            <span className="font-semibold">Segredo da assinatura</span>
                            <code className="break-all">{segredo}</code>
                        </p>
                    </section>
                )}

                {pendentes.length > 0 && (
                    <section aria-labelledby="pendentes" className="flex flex-col gap-3">
                        <h2 id="pendentes" className="placa text-secao">
                            Pedidos pendentes
                        </h2>
                        {pendentes.map((pedido) => (
                            <Comanda
                                key={pedido.id}
                                numero={telefone(pedido.telefone)}
                                rotulo={`Pedido pendente de ${pedido.telefone}`}
                                cabecalho={
                                    <p className="text-chapa-suave">
                                        {data(pedido.recebido_em)} {hora(pedido.recebido_em)}
                                    </p>
                                }
                                rodape={
                                    <>
                                        <p className="text-ketchup">{pedido.motivo}</p>
                                        <Link
                                            href={`/pdv?whatsapp=${pedido.id}`}
                                            className={classesDeBotao('principal')}
                                        >
                                            Lançar no PDV
                                        </Link>
                                    </>
                                }
                            >
                                {pedido.itens.map((item, posicao) => (
                                    <p key={posicao}>
                                        {item.quantidade} {item.nome}
                                    </p>
                                ))}
                            </Comanda>
                        ))}
                        <p className="text-chapa-suave">
                            "Lançar no PDV" abre o pedido com os itens para conferir; a venda tira o pedido daqui.
                        </p>
                    </section>
                )}
            </div>
        </>
    );
}

WhatsApp.layout = naRetaguarda;

import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import { Aviso, Botao, CabecalhoPagina, Comanda, Vazio } from '@/components/ui';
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
}

const MODOS: { valor: Modo; nome: string; apoio: string }[] = [
    { valor: 'desligado', nome: 'Desligado', apoio: 'A loja não recebe pedido pelo WhatsApp.' },
    { valor: 'manual', nome: 'Manual', apoio: 'O operador lê a conversa e lança no PDV como pedido do WhatsApp.' },
    {
        valor: 'link',
        nome: 'Link do cardápio',
        apoio: 'Mande a mensagem pronta; o cliente pede pelo cardápio digital.',
    },
    { valor: 'api', nome: 'API oficial', apoio: 'A integração homologada cria o pedido sozinha.' },
];

/** Modo de WhatsApp da loja (H74, RF-17 CA1 a CA4). */
export default function WhatsApp({ modo, modulo_ligado, mensagem, webhook, segredo, pendentes }: Props) {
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

                {(modo === 'api' || modo === 'qrcode') && (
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

                <section aria-labelledby="pendentes" className="flex flex-col gap-3">
                    <h2 id="pendentes" className="placa text-secao">
                        Pedidos pendentes
                    </h2>
                    {pendentes.length === 0 ? (
                        <Vazio titulo="Nenhum pedido pendente." />
                    ) : (
                        pendentes.map((pedido) => (
                            <Comanda
                                key={pedido.id}
                                numero={telefone(pedido.telefone)}
                                rotulo={`Pedido pendente de ${pedido.telefone}`}
                                cabecalho={
                                    <p className="text-chapa-suave">
                                        {data(pedido.recebido_em)} {hora(pedido.recebido_em)}
                                    </p>
                                }
                                rodape={<p className="text-ketchup">{pedido.motivo}</p>}
                            >
                                {pedido.itens.map((item, posicao) => (
                                    <p key={posicao}>
                                        {item.quantidade} {item.nome}
                                    </p>
                                ))}
                            </Comanda>
                        ))
                    )}
                    <p className="text-chapa-suave">Lance o pedido pendente no PDV marcando "Pedido do WhatsApp".</p>
                </section>
            </div>
        </>
    );
}

WhatsApp.layout = naRetaguarda;

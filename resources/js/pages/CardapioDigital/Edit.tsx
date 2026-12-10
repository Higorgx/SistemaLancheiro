import { Form, Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { PAUSAS, pedidoDePausa, RETOMAR, useConfirmacao } from '@/components/abertura-da-loja';
import { QrCode } from '@/components/qr-code';
import { Aviso, Botao, CabecalhoPagina, Campo } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Props {
    publicado: boolean;
    link: string;
    /** Módulo mesa ligado: mostra o QR do balcão. */
    tem_mesas: boolean;
    funcionamento: { aberto: boolean; texto: string };
    pausado: boolean;
    /** Só para quem mexe na configuração da loja (H147). */
    limites: { por_ip: number; por_loja: number } | null;
}

const opcoes = { preserveScroll: true };

/** Pausa de pedidos (H120): cozinha cheia, falta de entregador. Pede confirmação (H180 CA4). */
function Pausa({ funcionamento, pausado }: Pick<Props, 'funcionamento' | 'pausado'>) {
    const { pedir, dialogo } = useConfirmacao();
    return (
        <section aria-labelledby="pausa" className="flex flex-col gap-3">
            <h2 id="pausa" className="placa text-secao">
                Pedidos agora
            </h2>
            <p role="status" className="font-semibold">
                {funcionamento.texto}.
            </p>
            {pausado ? (
                <Botao variante="principal" className="self-start" onClick={() => pedir(RETOMAR)}>
                    Retomar pedidos
                </Botao>
            ) : (
                <div className="flex flex-wrap gap-3">
                    {PAUSAS.map(({ minutos, nome }) => (
                        <Botao key={nome} onClick={() => pedir(pedidoDePausa(minutos, nome))}>
                            {nome}
                        </Botao>
                    ))}
                </div>
            )}
            {dialogo}
        </section>
    );
}

/** Publicação do cardápio digital (H64): link pelo identificador público da loja e QR para ele. */
/** Limites de pedido contra abuso (H147): a loja escolhe dentro da faixa. */
function LimitesDePedido({ limites }: { limites: NonNullable<Props['limites']> }) {
    return (
        <Form
            action="/cardapio-digital/limites"
            method="put"
            options={opcoes}
            transform={(dados) => ({ por_ip: Number(dados.por_ip), por_loja: Number(dados.por_loja) })}
            aria-label="Limite de pedidos"
            className="flex flex-col gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <h2 className="placa text-secao">Limite de pedidos</h2>
                    <p className="text-chapa-suave">
                        Segura robô e brincadeira sem atrapalhar o movimento. Passou do limite, o cliente espera um
                        minuto.
                    </p>
                    <Campo
                        rotulo="Pedidos por minuto do mesmo aparelho"
                        name="por_ip"
                        type="number"
                        defaultValue={limites.por_ip}
                        ajuda="De 5 a 30."
                        erro={errors.por_ip}
                    />
                    <Campo
                        rotulo="Pedidos por minuto na loja toda"
                        name="por_loja"
                        type="number"
                        defaultValue={limites.por_loja}
                        ajuda="De 10 a 120, somando todos os clientes."
                        erro={errors.por_loja}
                    />
                    <Botao type="submit" className="self-start" disabled={processing}>
                        Salvar limites
                    </Botao>
                </>
            )}
        </Form>
    );
}

export default function CardapioDigital({
    publicado,
    link,
    tem_mesas: temMesas,
    funcionamento,
    pausado,
    limites,
}: Props) {
    const [enviando, setEnviando] = useState(false);
    const alternar = () =>
        router.put(
            '/cardapio-digital',
            { publicado: !publicado },
            {
                preserveScroll: true,
                onStart: () => setEnviando(true),
                onFinish: () => setEnviando(false),
            },
        );

    return (
        <>
            <Head title="Cardápio digital" />
            <CabecalhoPagina
                titulo="Cardápio digital"
                apoio="O cliente abre pelo link ou pelo QR Code, sem login, e vê só os produtos disponíveis."
            />
            <section className="flex max-w-xl flex-col gap-6">
                {publicado ? (
                    <>
                        <Aviso tom="sucesso">
                            <p>Cardápio no ar.</p>
                        </Aviso>
                        <p className="flex flex-col gap-1">
                            <span className="text-sm font-semibold">Link do cardápio</span>
                            <a
                                href={link}
                                target="_blank"
                                rel="noreferrer"
                                className="break-all underline"
                                translate="no"
                            >
                                {link}
                            </a>
                        </p>
                        <QrCode texto={link} rotulo="QR Code do cardápio digital" />
                        {temMesas && (
                            <div className="flex flex-col gap-2">
                                <h2 className="text-produto font-bold">QR do balcão</h2>
                                <p className="text-chapa-suave">
                                    Para imprimir e pôr no balcão ou na parede. Quem pede por ele, na retirada, pode
                                    escolher a mesa para a loja levar. O link do delivery não mostra essa opção.
                                </p>
                                <p className="flex flex-col gap-1">
                                    <span className="text-sm font-semibold">Link do balcão</span>
                                    <a
                                        href={`${link}?no_local=1`}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="break-all underline"
                                        translate="no"
                                    >
                                        {`${link}?no_local=1`}
                                    </a>
                                </p>
                                <QrCode texto={`${link}?no_local=1`} rotulo="QR do balcão" />
                            </div>
                        )}
                        <Botao onClick={alternar} disabled={enviando}>
                            Tirar do ar
                        </Botao>
                    </>
                ) : (
                    <>
                        <p>O cardápio está fora do ar. Quem abrir o link vê "página não encontrada".</p>
                        <Botao variante="principal" onClick={alternar} disabled={enviando}>
                            Publicar cardápio
                        </Botao>
                    </>
                )}
                <Pausa funcionamento={funcionamento} pausado={pausado} />
                <p>
                    Os dias e horários de abertura, e a abertura manual, ficam em{' '}
                    <Link href="/configuracoes#horario-de-abertura" className="font-semibold underline">
                        Configurações
                    </Link>
                    .
                </p>
                {limites && <LimitesDePedido limites={limites} />}
            </section>
        </>
    );
}

CardapioDigital.layout = naRetaguarda;

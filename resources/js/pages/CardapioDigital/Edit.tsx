import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import { QrCode } from '@/components/qr-code';
import { Aviso, Botao, CabecalhoPagina } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Props {
    publicado: boolean;
    link: string;
}

/** Publicação do cardápio digital (H64): link pelo identificador público da loja e QR para ele. */
export default function CardapioDigital({ publicado, link }: Props) {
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
            </section>
        </>
    );
}

CardapioDigital.layout = naRetaguarda;

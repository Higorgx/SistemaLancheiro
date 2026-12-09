import { Head, Link, usePoll } from '@inertiajs/react';

import { CabecalhoPagina, Vazio } from '@/components/ui';
import { data, hora, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Mensagem {
    id: number;
    telefone: string;
    texto: string;
    recebida_em: string;
    cliente: { id: number; nome: string } | null;
}

/** Mensagens recebidas no WhatsApp da loja (H96, RF-17 CA7). Atualiza a cada 20 s. */
export default function Mensagens({ mensagens }: { mensagens: Mensagem[] }) {
    usePoll(20_000);
    return (
        <>
            <Head title="Mensagens do WhatsApp" />
            <CabecalhoPagina
                titulo="Mensagens do WhatsApp"
                apoio="O que os clientes escreveram, da mais nova à mais antiga. Ficam guardadas por 30 dias."
            />
            {mensagens.length === 0 ? (
                <Vazio titulo="Nenhuma mensagem ainda." />
            ) : (
                <ul aria-label="Mensagens" className="flex max-w-2xl flex-col divide-y divide-linha">
                    {mensagens.map((mensagem) => (
                        <li key={mensagem.id} className="flex flex-col gap-1 py-3">
                            <p className="flex flex-wrap items-baseline justify-between gap-2">
                                <span className="font-semibold">
                                    {mensagem.cliente ? (
                                        <Link href={`/clientes/${mensagem.cliente.id}`} className="underline">
                                            {mensagem.cliente.nome}
                                        </Link>
                                    ) : (
                                        'Cliente sem cadastro'
                                    )}{' '}
                                    <span className="numeros font-normal text-chapa-suave">
                                        {telefone(mensagem.telefone)}
                                    </span>
                                </span>
                                <span className="numeros text-chapa-suave">
                                    {data(mensagem.recebida_em)} {hora(mensagem.recebida_em)}
                                </span>
                            </p>
                            <p className="break-words whitespace-pre-line">{mensagem.texto}</p>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Mensagens.layout = naRetaguarda;

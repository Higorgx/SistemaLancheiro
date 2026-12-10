import { Form, Head, Link, usePage, usePoll } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Campo, Vazio } from '@/components/ui';
import { data, hora, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Mensagem {
    id: number;
    texto: string;
    em: string;
    de: 'cliente' | 'loja';
}

interface Conversa {
    telefone: string;
    ultima_em: string;
    recebidas: number;
    nome_do_perfil: string | null;
    cliente: { id: number; nome: string } | null;
    mensagens: Mensagem[];
}

const nomeDa = (conversa: Conversa) => conversa.cliente?.nome ?? conversa.nome_do_perfil ?? telefone(conversa.telefone);

/** Número sem cadastro: salva o cliente com o nome do perfil e o telefone já preenchidos (H105 CA3). */
function SalvarCliente({ conversa }: { conversa: Conversa }) {
    return (
        <Form
            action="/clientes"
            method="post"
            options={{ preserveScroll: true }}
            aria-label="Salvar cliente"
            className="flex flex-col gap-3 rounded-ui bg-papel p-4"
        >
            {({ errors: erros, processing }) => (
                <>
                    <p className="font-semibold">Este número não é cliente cadastrado.</p>
                    <input type="hidden" name="telefone" value={conversa.telefone} />
                    <Campo
                        rotulo="Nome do cliente"
                        name="nome"
                        autoComplete="off"
                        maxLength={120}
                        required
                        defaultValue={conversa.nome_do_perfil ?? ''}
                        ajuda={`Telefone ${telefone(conversa.telefone)}.`}
                        erro={erros.nome ?? erros.telefone}
                    />
                    <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                        {processing ? 'Salvando…' : 'Salvar cliente'}
                    </Botao>
                </>
            )}
        </Form>
    );
}

function ConversaAberta({ conversa }: { conversa: Conversa }) {
    return (
        <section aria-label={`Conversa com ${nomeDa(conversa)}`} className="flex min-w-0 flex-col gap-4">
            <header className="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h2 className="placa text-secao">
                        {conversa.cliente ? (
                            <Link href={`/clientes/${conversa.cliente.id}`} className="underline">
                                {conversa.cliente.nome}
                            </Link>
                        ) : (
                            nomeDa(conversa)
                        )}
                    </h2>
                    <p className="numeros text-chapa-suave">{telefone(conversa.telefone)}</p>
                </div>
                <Link href="/whatsapp/mensagens" preserveScroll className="font-semibold underline lg:hidden">
                    Todas as conversas
                </Link>
            </header>
            {!conversa.cliente && <SalvarCliente key={conversa.telefone} conversa={conversa} />}
            <ol aria-label="Mensagens" className="flex flex-col gap-2">
                {conversa.mensagens.map((mensagem) => (
                    <li
                        key={`${mensagem.de}-${mensagem.id}`}
                        className={`flex max-w-[85%] flex-col gap-1 rounded-ui border px-3 py-2 ${
                            mensagem.de === 'loja'
                                ? 'self-end border-linha bg-balcao'
                                : 'self-start border-linha bg-papel'
                        }`}
                    >
                        <span className="text-apoio text-chapa-suave">
                            {mensagem.de === 'loja' ? 'Loja' : nomeDa(conversa)} ·{' '}
                            <span className="numeros">
                                {data(mensagem.em)} {hora(mensagem.em)}
                            </span>
                        </span>
                        <p className="break-words whitespace-pre-line">{mensagem.texto}</p>
                    </li>
                ))}
            </ol>
        </section>
    );
}

/** Conversas do WhatsApp da loja, uma por número (H96, H105). Atualiza a cada 20 s. */
export default function Mensagens({ conversas }: { conversas: Conversa[] }) {
    usePoll(20_000);
    // A conversa aberta fica no endereço: o cadastro do cliente volta para ela (H105 CA3).
    const aberta = new URL(usePage().url, window.location.origin).searchParams.get('telefone');
    const conversa = conversas.find((outra) => outra.telefone === aberta) ?? null;
    return (
        <>
            <Head title="Mensagens do WhatsApp" />
            <CabecalhoPagina
                titulo="Mensagens do WhatsApp"
                apoio="Uma conversa por número, a mais recente primeiro. As mensagens ficam guardadas por 30 dias."
            />
            {conversas.length === 0 ? (
                <Vazio titulo="Nenhuma mensagem ainda." />
            ) : (
                <div className="grid gap-6 lg:grid-cols-[20rem_1fr]">
                    <nav aria-label="Conversas" className={conversa ? 'hidden lg:block' : undefined}>
                        <ul className="flex flex-col divide-y divide-linha">
                            {conversas.map((outra) => {
                                const ultima = outra.mensagens[outra.mensagens.length - 1];
                                return (
                                    <li key={outra.telefone}>
                                        <Link
                                            href={`/whatsapp/mensagens?telefone=${outra.telefone}`}
                                            preserveScroll
                                            aria-current={outra.telefone === aberta ? 'true' : undefined}
                                            className="flex w-full flex-col gap-1 px-2 py-3 text-left hover:bg-balcao aria-current:bg-balcao"
                                        >
                                            <span className="flex items-baseline justify-between gap-2">
                                                <span className="min-w-0 truncate font-semibold">{nomeDa(outra)}</span>
                                                <span className="numeros shrink-0 text-apoio text-chapa-suave">
                                                    {hora(outra.ultima_em)}
                                                </span>
                                            </span>
                                            <span className="flex items-baseline justify-between gap-2 text-chapa-suave">
                                                <span className="min-w-0 truncate">{ultima?.texto}</span>
                                                <span className="numeros shrink-0 text-apoio">
                                                    {outra.recebidas === 1
                                                        ? '1 mensagem'
                                                        : `${outra.recebidas} mensagens`}
                                                </span>
                                            </span>
                                            {!outra.cliente && (
                                                <span className="text-apoio font-semibold">Sem cadastro</span>
                                            )}
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    </nav>
                    {conversa ? (
                        <ConversaAberta conversa={conversa} />
                    ) : (
                        <p className="hidden text-chapa-suave lg:block">Escolha uma conversa.</p>
                    )}
                </div>
            )}
        </>
    );
}

Mensagens.layout = naRetaguarda;

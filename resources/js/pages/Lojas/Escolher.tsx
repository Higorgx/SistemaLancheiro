import { Form, Head, usePage } from '@inertiajs/react';

import { Vazio } from '@/components/ui';
import { esquecerPaginasGuardadas } from '@/pwa';
import type { Loja } from '@/types/inertia';

export default function Escolher({ lojas }: { lojas: Loja[] }) {
    const { auth } = usePage().props;

    return (
        <main id="conteudo" className="mx-auto flex min-h-dvh w-full max-w-xl flex-col gap-6 px-6 py-12">
            <Head title="Escolher loja" />
            <p className="placa text-secao">Lancheiro</p>
            <h1 className="placa text-placa">Em qual loja você vai trabalhar?</h1>
            {lojas.length === 0 ? (
                <Vazio titulo="Você ainda não tem acesso a nenhuma loja.">
                    Peça ao responsável pela loja um convite para o seu e-mail.
                </Vazio>
            ) : (
                <ul className="flex flex-col border-t border-linha">
                    {lojas.map((loja) => (
                        <li key={loja.id} className="border-b border-linha">
                            <Form action="/lojas/ativa" method="post">
                                {({ processing }) => (
                                    <button
                                        type="submit"
                                        name="loja_id"
                                        value={loja.id}
                                        disabled={processing}
                                        aria-current={auth.loja?.id === loja.id ? 'true' : undefined}
                                        className="flex min-h-14 w-full items-center justify-between gap-4 px-2 text-left text-produto font-bold hover:bg-papel"
                                    >
                                        {loja.nome}
                                        {auth.loja?.id === loja.id && (
                                            <span className="text-apoio font-semibold text-chapa-suave">
                                                Loja atual
                                            </span>
                                        )}
                                    </button>
                                )}
                            </Form>
                        </li>
                    ))}
                </ul>
            )}
            <Form action="/logout" method="post" onBefore={() => void esquecerPaginasGuardadas()}>
                <button type="submit" className="min-h-11 font-semibold text-chapa-suave underline hover:text-chapa">
                    Sair
                </button>
            </Form>
        </main>
    );
}

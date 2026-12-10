import { Form, Head, Link, usePage } from '@inertiajs/react';

import { Vazio } from '@/components/ui';
import { esquecerPaginasGuardadas } from '@/pwa';
import type { Loja } from '@/types/inertia';

export default function Escolher({ lojas, administrador }: { lojas: Loja[]; administrador: boolean }) {
    const { auth } = usePage().props;

    return (
        <main id="conteudo" className="flex min-h-dvh animate-tela flex-col gap-6 px-6 py-12 md:px-16">
            <Head title="Escolher loja" />
            <p translate="no" className="placa text-secao">
                Lancheiro
            </p>
            <h1 className="placa text-placa">Em qual loja você vai trabalhar?</h1>
            {lojas.length === 0 ? (
                <Vazio titulo="Você ainda não tem acesso a nenhuma loja.">
                    Peça ao responsável pela loja um convite para o seu e-mail.
                </Vazio>
            ) : (
                <ul className="flex w-full max-w-xl flex-col border-t border-linha">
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
                                        className="pressiona flex min-h-14 w-full items-center justify-between gap-4 px-2 text-left text-produto font-bold hover:bg-papel disabled:text-chapa-suave"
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
            {administrador && (
                <Link
                    href="/plataforma"
                    className="min-h-11 self-start font-semibold underline underline-offset-4 hover:text-chapa"
                >
                    Administração da plataforma
                </Link>
            )}
            <Link
                href="/lojas/nova"
                className="min-h-11 self-start font-semibold underline underline-offset-4 hover:text-chapa"
            >
                Criar outra loja
            </Link>
            <Form action="/logout" method="post" onBefore={() => void esquecerPaginasGuardadas()}>
                <button
                    type="submit"
                    className="min-h-11 font-semibold text-chapa-suave underline underline-offset-4 hover:text-chapa"
                >
                    Sair
                </button>
            </Form>
        </main>
    );
}

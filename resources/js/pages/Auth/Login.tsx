import { Form, Head, Link } from '@inertiajs/react';
import { useEffect } from 'react';

import { AvisosRapidos } from '@/components/retorno';
import { Botao, Campo } from '@/components/ui';
import { esquecerPaginasGuardadas } from '@/pwa';

/** A placa da entrada: a marca em letra de placa de preços, como no balcão (docs/design.md, 1). */
export function Placa() {
    return (
        <div className="flex flex-col justify-end gap-6 bg-trilho px-6 pt-16 pb-8 text-trilho-texto lg:sticky lg:top-0 lg:h-dvh lg:p-12">
            {/* Telas de entrada não usam a Moldura: o aviso do servidor (inertia::flash) aparece por aqui.
                Fica dentro da placa porque a região dos avisos é uma caixa e viraria coluna da grade. */}
            <AvisosRapidos />
            <p translate="no" className="placa text-[clamp(3.5rem,9vw,7.5rem)] leading-[0.9]">
                Lancheiro
            </p>
            <div className="comanda-picote border-trilho-texto/30" />
            <p className="max-w-[32ch] text-produto">
                Do balcão à cozinha, o mesmo pedido. Mesmo quando a internet cai.
            </p>
        </div>
    );
}

export default function Login() {
    // Quem chega ao login não pode abrir offline o PDV de quem estava antes neste aparelho.
    useEffect(() => void esquecerPaginasGuardadas(), []);

    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Entrar" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-8 px-6 py-12 lg:px-16">
                <h1 className="placa text-placa">Entrar na loja</h1>
                <Form
                    action="/login"
                    method="post"
                    resetOnError={['password']}
                    className="flex w-full max-w-md flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <Campo
                                rotulo="E-mail"
                                name="email"
                                type="email"
                                autoComplete="username"
                                spellCheck={false}
                                required
                                erro={errors.email}
                            />
                            <Campo
                                rotulo="Senha"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                erro={errors.password}
                            />
                            <label className="flex min-h-11 cursor-pointer items-center gap-3 self-start">
                                <input
                                    type="checkbox"
                                    name="lembrar"
                                    value="1"
                                    className="size-5 accent-(--color-chapa)"
                                />
                                Manter conectado neste aparelho
                            </label>
                            <Botao
                                type="submit"
                                variante="principal"
                                className="min-h-14 self-start"
                                disabled={processing}
                            >
                                {processing ? 'Entrando…' : 'Entrar'}
                            </Botao>
                            <Link
                                href="/esqueci-a-senha"
                                className="inline-flex min-h-11 items-center self-start font-semibold underline"
                            >
                                Esqueci minha senha
                            </Link>
                        </>
                    )}
                </Form>
                <p>
                    Ainda não tem loja?{' '}
                    <Link href="/cadastro" className="font-semibold underline">
                        Criar minha loja
                    </Link>
                </p>
            </main>
        </div>
    );
}

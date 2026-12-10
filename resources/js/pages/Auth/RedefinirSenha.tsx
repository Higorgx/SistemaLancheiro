import { Form, Head, Link } from '@inertiajs/react';

import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { Placa } from '@/pages/Auth/Login';

/** Nova senha pelo link do e-mail; link vencido ou já usado manda pedir outro. */
export default function RedefinirSenha({ token, email, valido }: { token: string; email: string; valido: boolean }) {
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Nova senha" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-8 px-6 py-12 lg:px-16">
                <h1 className="placa text-placa">Nova senha</h1>
                {valido ? (
                    <Form
                        action="/redefinir-senha"
                        method="post"
                        resetOnError={['password', 'password_confirmation']}
                        className="flex w-full max-w-md flex-col gap-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={errors} />
                                <input type="hidden" name="token" value={token} />
                                <Campo
                                    rotulo="E-mail"
                                    name="email"
                                    type="email"
                                    autoComplete="username"
                                    value={email}
                                    readOnly
                                    erro={errors.email}
                                />
                                <Campo
                                    rotulo="Nova senha"
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    erro={errors.password}
                                />
                                <Campo
                                    rotulo="Repita a nova senha"
                                    name="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                />
                                <p className="text-apoio text-chapa-suave">
                                    Trocar a senha encerra a conta em todos os aparelhos.
                                </p>
                                <Botao
                                    type="submit"
                                    variante="principal"
                                    className="min-h-14 self-start"
                                    disabled={processing}
                                >
                                    {processing ? 'Salvando…' : 'Salvar a nova senha'}
                                </Botao>
                            </>
                        )}
                    </Form>
                ) : (
                    <div className="flex max-w-md flex-col gap-4">
                        <p>Este link venceu ou já foi usado. Peça outro: ele vale por 60 minutos.</p>
                        <Link href="/esqueci-a-senha" className="font-semibold underline">
                            Pedir outro link
                        </Link>
                    </div>
                )}
                <Link href="/login" className="inline-flex min-h-11 items-center self-start font-semibold underline">
                    Voltar para o login
                </Link>
            </main>
        </div>
    );
}

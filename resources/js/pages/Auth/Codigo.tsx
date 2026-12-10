import { Form, Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { useEspera } from '@/espera';
import { Placa } from '@/pages/Auth/Login';

export default function Codigo({ pode_lembrar }: { pode_lembrar: boolean }) {
    // O servidor manda no máximo um código por minuto para a mesma pessoa.
    const [espera, comecarEspera] = useEspera(60);
    const [mandando, setMandando] = useState(false);
    const mandarPorEmail = () =>
        router.post(
            '/login/codigo-por-email',
            {},
            {
                preserveScroll: true,
                onStart: () => setMandando(true),
                onFinish: () => setMandando(false),
                onSuccess: comecarEspera,
            },
        );
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Código de acesso" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-6 px-6 py-12 lg:px-16">
                <h1 className="placa text-placa">Código de acesso</h1>
                <p className="max-w-md">
                    Abra o aplicativo autenticador e digite o código de 6 dígitos do Lancheiro, ou o código que mandamos
                    para o seu e-mail.
                </p>
                <Form
                    action="/login/codigo"
                    method="post"
                    resetOnError={['codigo']}
                    className="flex w-full max-w-md flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <FocoNoPrimeiroErro erros={errors} />
                            <Campo
                                rotulo="Código"
                                name="codigo"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                pattern="[0-9]{6}"
                                maxLength={6}
                                spellCheck={false}
                                required
                                erro={errors.codigo}
                            />
                            {pode_lembrar && (
                                <label className="flex min-h-11 cursor-pointer items-center gap-3 self-start">
                                    <input
                                        type="checkbox"
                                        name="lembrar_aparelho"
                                        value="1"
                                        className="size-5 accent-(--color-chapa)"
                                    />
                                    Lembrar deste aparelho por 30 dias
                                </label>
                            )}
                            <Botao
                                type="submit"
                                variante="principal"
                                className="min-h-14 self-start"
                                disabled={processing}
                            >
                                {processing ? 'Conferindo…' : 'Entrar'}
                            </Botao>
                        </>
                    )}
                </Form>
                <p className="max-w-md">
                    Perdeu o aplicativo?{' '}
                    <button
                        type="button"
                        disabled={mandando || espera > 0}
                        onClick={mandarPorEmail}
                        className="min-h-11 cursor-pointer font-semibold underline disabled:cursor-default disabled:text-chapa-suave disabled:no-underline"
                    >
                        {mandando
                            ? 'Mandando…'
                            : espera > 0
                              ? `Enviar de novo em ${espera} s`
                              : 'Enviar código de autenticação por e-mail'}
                    </button>{' '}
                    ou{' '}
                    <Link href="/esqueci-a-senha#suporte" className="font-semibold underline">
                        peça ajuda ao suporte
                    </Link>
                    . O código do e-mail vale por 5 minutos; a resposta do suporte chega em 3 a 5 dias úteis.
                </p>
                <Link href="/login" className="inline-flex min-h-11 items-center self-start font-semibold underline">
                    Voltar para o login
                </Link>
            </main>
        </div>
    );
}

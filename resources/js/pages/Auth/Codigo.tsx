import { Form, Head, Link } from '@inertiajs/react';

import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { Placa } from '@/pages/Auth/Login';

export default function Codigo() {
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Código de acesso" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-6 px-6 py-12 lg:px-16">
                <h1 className="placa text-placa">Código do aplicativo</h1>
                <p className="max-w-md">Abra o aplicativo autenticador e digite o código de 6 dígitos do Lancheiro.</p>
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
                    <Link href="/esqueci-a-senha#suporte" className="font-semibold underline">
                        Peça ajuda ao suporte
                    </Link>
                    . A resposta chega em 3 a 5 dias úteis.
                </p>
                <Link href="/login" className="font-semibold underline">
                    Voltar para o login
                </Link>
            </main>
        </div>
    );
}

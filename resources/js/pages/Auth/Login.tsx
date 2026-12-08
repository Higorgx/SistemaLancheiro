import { Form, Head } from '@inertiajs/react';
import { useEffect } from 'react';

import { Botao, Campo } from '@/components/ui';
import { esquecerPaginasGuardadas } from '@/pwa';

export default function Login() {
    // Quem chega ao login não pode abrir offline o PDV de quem estava antes neste aparelho.
    useEffect(() => void esquecerPaginasGuardadas(), []);

    return (
        <main id="conteudo" className="mx-auto flex min-h-dvh w-full max-w-md flex-col justify-center gap-8 px-6 py-12">
            <Head title="Entrar" />
            <header className="flex flex-col gap-2">
                <p className="placa text-placa-g">Lancheiro</p>
                <h1 className="placa text-secao">Entrar na loja</h1>
            </header>
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-5">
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
                        <Botao type="submit" variante="principal" className="min-h-14 self-start" disabled={processing}>
                            {processing ? 'Entrando…' : 'Entrar'}
                        </Botao>
                    </>
                )}
            </Form>
        </main>
    );
}

import { Form, Head, Link } from '@inertiajs/react';

import { Aviso, Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { Placa } from '@/pages/Auth/Login';

interface Convite {
    loja: string;
    email: string;
    perfil: string;
    tem_conta: boolean;
}

export default function Aceitar({ convite, recusa }: { convite: Convite | null; recusa: string | null }) {
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Aceitar convite" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-6 px-6 py-12 lg:px-16">
                {convite ? (
                    <>
                        <h1 className="placa text-placa">Convite para a {convite.loja}</h1>
                        <p className="max-w-md">
                            Perfil: <strong>{convite.perfil}</strong>. Conta: <strong>{convite.email}</strong>.
                        </p>
                        <Form
                            action={window.location.pathname}
                            method="post"
                            resetOnError={['password']}
                            className="flex w-full max-w-md flex-col gap-5"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <FocoNoPrimeiroErro erros={errors} />
                                    {errors.convite && (
                                        <Aviso tom="erro">
                                            <p>{errors.convite}</p>
                                        </Aviso>
                                    )}
                                    {!convite.tem_conta && (
                                        <Campo
                                            rotulo="Seu nome"
                                            name="nome"
                                            autoComplete="name"
                                            maxLength={120}
                                            required
                                            erro={errors.nome}
                                        />
                                    )}
                                    <Campo
                                        rotulo={convite.tem_conta ? 'Senha da sua conta' : 'Crie uma senha'}
                                        name="password"
                                        type="password"
                                        autoComplete={convite.tem_conta ? 'current-password' : 'new-password'}
                                        minLength={8}
                                        maxLength={128}
                                        required
                                        ajuda={
                                            convite.tem_conta
                                                ? 'Você já tem conta com este e-mail: a loja entra nela.'
                                                : 'Pelo menos 8 caracteres.'
                                        }
                                        erro={errors.password}
                                    />
                                    <Botao
                                        type="submit"
                                        variante="principal"
                                        className="min-h-14 self-start"
                                        disabled={processing}
                                    >
                                        {processing ? 'Aceitando…' : 'Aceitar convite'}
                                    </Botao>
                                </>
                            )}
                        </Form>
                    </>
                ) : (
                    <>
                        <h1 className="placa text-placa">Convite recusado</h1>
                        <p className="max-w-md">{recusa}</p>
                        <Link href="/login" className="font-semibold underline">
                            Entrar na loja
                        </Link>
                    </>
                )}
            </main>
        </div>
    );
}

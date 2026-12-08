import { Form, Head, Link } from '@inertiajs/react';

import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { Placa } from '@/pages/Auth/Login';

// Os mesmos três modelos de `Modelo` em src/models/configuracao.rs (D-27).
export const MODELOS = [
    { valor: 'so_delivery', nome: 'Só delivery', resumo: 'Entrega, cardápio digital e WhatsApp. Sem mesas.' },
    { valor: 'balcao_mesas', nome: 'Balcão + mesas', resumo: 'Venda no balcão e atendimento em mesa.' },
    {
        valor: 'hamburgueria_completa',
        nome: 'Hamburgueria completa',
        resumo: 'Balcão, mesas, entrega, cardápio digital e cozinha por estação.',
    },
];

export default function Cadastro() {
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Criar loja" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-8 px-6 py-12 lg:px-16">
                <h1 className="placa text-placa">Criar minha loja</h1>
                <Form
                    action="/cadastro"
                    method="post"
                    resetOnError={['password']}
                    className="flex w-full max-w-md flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <FocoNoPrimeiroErro erros={errors} />
                            <Campo
                                rotulo="Seu nome"
                                name="nome"
                                autoComplete="name"
                                required
                                maxLength={120}
                                erro={errors.nome}
                            />
                            <Campo
                                rotulo="E-mail"
                                name="email"
                                type="email"
                                autoComplete="username"
                                maxLength={255}
                                spellCheck={false}
                                required
                                erro={errors.email}
                            />
                            <Campo
                                rotulo="Senha"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                minLength={8}
                                maxLength={128}
                                required
                                ajuda="Pelo menos 8 caracteres."
                                erro={errors.password}
                            />
                            <Campo
                                rotulo="Nome da loja"
                                name="loja"
                                autoComplete="organization"
                                maxLength={120}
                                required
                                erro={errors.loja}
                            />
                            <fieldset className="flex flex-col gap-2">
                                <legend className="mb-2 font-semibold">Como a loja funciona</legend>
                                {MODELOS.map((modelo, indice) => (
                                    <label
                                        key={modelo.valor}
                                        className="flex min-h-12 cursor-pointer items-start gap-3 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 py-2 transition-colors duration-(--duracao-toque) ease-toque hover:border-chapa has-checked:border-chapa has-checked:bg-balcao"
                                    >
                                        <input
                                            type="radio"
                                            name="modelo"
                                            value={modelo.valor}
                                            defaultChecked={indice === 1}
                                            className="mt-1 size-5 accent-(--color-chapa)"
                                        />
                                        <span className="flex flex-col">
                                            <span className="font-semibold">{modelo.nome}</span>
                                            <span className="text-apoio text-chapa-suave">{modelo.resumo}</span>
                                        </span>
                                    </label>
                                ))}
                                <p className="text-apoio text-chapa-suave">Dá para mudar depois, nas configurações.</p>
                                {errors.modelo && (
                                    <p role="alert" className="text-apoio text-ketchup">
                                        {errors.modelo}
                                    </p>
                                )}
                            </fieldset>
                            <Botao
                                type="submit"
                                variante="principal"
                                className="min-h-14 self-start"
                                disabled={processing}
                            >
                                {processing ? 'Criando a loja…' : 'Criar loja'}
                            </Botao>
                        </>
                    )}
                </Form>
                <p>
                    Já tem conta?{' '}
                    <Link href="/login" className="font-semibold underline">
                        Entrar na loja
                    </Link>
                </p>
            </main>
        </div>
    );
}

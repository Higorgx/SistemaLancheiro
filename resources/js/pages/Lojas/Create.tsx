import { Form, Head, Link } from '@inertiajs/react';

import { EnderecoDaLoja } from '@/components/endereco-da-loja';
import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { Placa } from '@/pages/Auth/Login';
import { EscolhaDoModelo } from '@/pages/Cadastro/Create';
import { esquecerPaginasGuardadas } from '@/pwa';

/**
 * Dados da loja: obrigatórios no primeiro acesso depois do cadastro (pedido do usuário, 2026-12-10)
 * e o mesmo formulário para quem já tem loja e cria outra (C-007).
 */
export default function NovaLoja({ primeira }: { primeira: boolean }) {
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,4fr)_minmax(0,5fr)]">
            <Head title={primeira ? 'Dados da sua loja' : 'Criar outra loja'} />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-8 px-6 py-12 lg:px-16">
                <div className="flex flex-col gap-2">
                    <h1 className="placa text-placa">{primeira ? 'Dados da sua loja' : 'Criar outra loja'}</h1>
                    <p className="max-w-prose text-chapa-suave">
                        {primeira
                            ? 'Falta só isto para começar. O endereço aparece no cardápio digital e calcula a taxa e o tempo da entrega.'
                            : 'Você entra como proprietário da loja nova, com a mesma conta e a mesma senha.'}
                    </p>
                </div>
                <Form action="/lojas" method="post" className="flex w-full max-w-xl flex-col gap-6">
                    {({ errors, processing }) => (
                        <>
                            <FocoNoPrimeiroErro erros={errors} />
                            <Campo
                                rotulo="Nome da loja"
                                name="loja"
                                autoComplete="organization"
                                maxLength={120}
                                required
                                erro={errors.loja}
                            />
                            <EscolhaDoModelo erro={errors.modelo} />
                            <EnderecoDaLoja erros={errors} />
                            <Botao
                                type="submit"
                                variante="principal"
                                className="min-h-14 self-start"
                                disabled={processing}
                            >
                                {processing ? 'Criando a loja…' : primeira ? 'Salvar e começar' : 'Criar loja'}
                            </Botao>
                        </>
                    )}
                </Form>
                {primeira ? (
                    <Form action="/logout" method="post" onBefore={() => void esquecerPaginasGuardadas()}>
                        <button
                            type="submit"
                            className="min-h-11 font-semibold text-chapa-suave underline underline-offset-4 hover:text-chapa"
                        >
                            Sair
                        </button>
                    </Form>
                ) : (
                    <Link href="/lojas" className="min-h-11 self-start font-semibold underline underline-offset-4">
                        Voltar para as lojas
                    </Link>
                )}
            </main>
        </div>
    );
}

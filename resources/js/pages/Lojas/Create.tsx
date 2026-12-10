import { Form, Head, Link } from '@inertiajs/react';

import { EnderecoDaLoja } from '@/components/endereco-da-loja';
import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { EscolhaDoModelo } from '@/pages/Cadastro/Create';

export default function NovaLoja() {
    return (
        <main id="conteudo" className="flex min-h-dvh animate-tela flex-col gap-8 px-6 py-12 md:px-16">
            <Head title="Criar outra loja" />
            <p translate="no" className="placa text-secao">
                Lancheiro
            </p>
            <h1 className="placa text-placa">Criar outra loja</h1>
            <Form action="/lojas" method="post" className="flex w-full max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <FocoNoPrimeiroErro erros={errors} />
                        <p>Você entra como proprietário da loja nova, com a mesma conta e a mesma senha.</p>
                        <Campo
                            rotulo="Nome da loja"
                            name="loja"
                            autoComplete="organization"
                            maxLength={120}
                            required
                            erro={errors.loja}
                        />
                        <EnderecoDaLoja erros={errors} />
                        <EscolhaDoModelo erro={errors.modelo} />
                        <Botao type="submit" variante="principal" className="min-h-14 self-start" disabled={processing}>
                            {processing ? 'Criando a loja…' : 'Criar loja'}
                        </Botao>
                    </>
                )}
            </Form>
            <Link href="/lojas" className="min-h-11 self-start font-semibold underline underline-offset-4">
                Voltar para as lojas
            </Link>
        </main>
    );
}

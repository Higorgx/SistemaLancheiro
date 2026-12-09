import { Head, Link } from '@inertiajs/react';

import { Aviso, classesDeBotao } from '@/components/ui';

interface Props {
    loja: string;
    link: string;
    numero: string;
}

/** Pedido do cardápio recebido pela loja (H66); o status entra na H68. */
export default function PedidoDoCardapio({ loja, link, numero }: Props) {
    return (
        <main id="conteudo" className="mx-auto flex min-h-dvh max-w-xl flex-col gap-4 bg-papel px-4 py-6">
            <Head title={`Pedido ${numero} — ${loja}`} />
            <h1 className="placa text-2xl">{loja}</h1>
            <Aviso tom="sucesso">
                <p>
                    Pedido <strong className="numeros">{numero}</strong> recebido pela loja.
                </p>
            </Aviso>
            <Link href={link} className={classesDeBotao()}>
                Voltar ao cardápio
            </Link>
        </main>
    );
}

import { Head, Link, usePoll } from '@inertiajs/react';

import { Aviso, classesDeBotao } from '@/components/ui';
import { hora, reais } from '@/formatos';

interface Props {
    loja: string;
    link: string;
    numero: string;
    tipo_de_entrega: 'entrega' | 'retirada' | null;
    status: string | null;
    estimativa_minutos: number | null;
    total_centavos: number;
    criado_em: string;
}

const STATUS: Record<string, string> = {
    recebido: 'Recebido pela loja',
    em_preparo: 'Em preparo',
    saiu_para_entrega: 'Saiu para entrega',
    entregue: 'Entregue',
    retirado: 'Retirado',
};

/** Acompanhamento do pedido do cardápio pelo link (H66, H68 CA2, CA4): consulta a cada 15 s. */
export default function PedidoDoCardapio(props: Props) {
    const terminou = props.status === 'entregue' || props.status === 'retirado';
    usePoll(15_000, {}, { autoStart: !terminou });
    const previsto =
        props.estimativa_minutos !== null
            ? hora(new Date(new Date(props.criado_em).getTime() + props.estimativa_minutos * 60_000))
            : null;

    return (
        <main id="conteudo" className="mx-auto flex min-h-dvh max-w-xl flex-col gap-4 bg-papel px-4 py-6">
            <Head title={`Pedido ${props.numero} — ${props.loja}`} />
            <h1 className="placa text-2xl">{props.loja}</h1>
            <Aviso tom="sucesso">
                <p>
                    Pedido <strong className="numeros">{props.numero}</strong> recebido pela loja.
                </p>
            </Aviso>
            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
                <dt className="font-semibold">Situação</dt>
                <dd aria-live="polite">{props.status ? STATUS[props.status] : 'Recebido pela loja'}</dd>
                <dt className="font-semibold">Como recebe</dt>
                <dd>{props.tipo_de_entrega === 'entrega' ? 'Entrega' : 'Retirada na loja'}</dd>
                {previsto && !terminou && (
                    <>
                        <dt className="font-semibold">Previsão</dt>
                        <dd className="numeros">
                            {previsto} ({props.estimativa_minutos} min)
                        </dd>
                    </>
                )}
                <dt className="font-semibold">Total</dt>
                <dd className="numeros">{reais(props.total_centavos)}</dd>
            </dl>
            <Link href={props.link} className={classesDeBotao()}>
                Voltar ao cardápio
            </Link>
        </main>
    );
}

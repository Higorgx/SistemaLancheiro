import { Head, Link, usePoll } from '@inertiajs/react';

import { useState } from 'react';

import { chaveDoUltimoPedido } from '@/catalogo';
import { QrCode } from '@/components/qr-code';
import { Aviso, Botao, classesDeBotao } from '@/components/ui';
import { hora, reais } from '@/formatos';

interface Props {
    loja: string;
    link: string;
    numero: string;
    tipo_de_entrega: 'entrega' | 'retirada' | null;
    status: string | null;
    estimativa_minutos: number | null;
    total_centavos: number;
    pagamento: 'pix_chave' | 'dinheiro' | 'cartao' | null;
    troco_para_centavos: number | null;
    pago: boolean;
    /** Copia e cola do Pix pela chave da loja, enquanto o pedido não foi pago. */
    pix: string | null;
    /** Pedido feito pelo QR Code da mesa. */
    mesa: string | null;
    /** Retirada que a loja leva até a mesa (pedido pelo QR do balcão). */
    levar_na_mesa: string | null;
    /** A cozinha marcou pronto. */
    pronto: boolean;
    criado_em: string;
}

function comoPaga(props: Props): string | null {
    if (props.pago) return 'Pago';
    if (props.pagamento === 'pix_chave') return 'Pix';
    if (props.pagamento === 'cartao') return 'Cartão na maquininha';
    if (props.pagamento === 'dinheiro')
        return props.troco_para_centavos ? `Dinheiro, troco para ${reais(props.troco_para_centavos)}` : 'Dinheiro';
    return null;
}

function PixDoPedido({ codigo, valor }: { codigo: string; valor: number }) {
    const [copiado, setCopiado] = useState(false);
    return (
        <section
            aria-labelledby="pague-com-pix"
            className="flex flex-col gap-3 rounded-ui border-[1.5px] border-linha p-4"
        >
            <h2 id="pague-com-pix" className="placa text-secao">
                Pague {reais(valor)} no Pix
            </h2>
            <p className="text-apoio text-chapa-suave">
                Abra o app do banco e leia o QR Code, ou copie o código. A loja confere o recebimento.
            </p>
            <QrCode texto={codigo} rotulo={`QR Code do Pix de ${reais(valor)}`} />
            <Botao
                onClick={() =>
                    void navigator.clipboard.writeText(codigo).then(() => {
                        setCopiado(true);
                        window.setTimeout(() => setCopiado(false), 3000);
                    })
                }
            >
                {copiado ? 'Código copiado' : 'Copiar código Pix'}
            </Botao>
        </section>
    );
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
    const prontoParaRetirar = props.tipo_de_entrega === 'retirada' && props.pronto && !props.mesa;
    const terminou = props.status === 'entregue' || props.status === 'retirado' || prontoParaRetirar;
    usePoll(15_000, {}, { autoStart: !terminou });
    const previsto =
        props.estimativa_minutos !== null
            ? hora(new Date(new Date(props.criado_em).getTime() + props.estimativa_minutos * 60_000))
            : null;

    return (
        <main id="conteudo" className="mx-auto flex min-h-dvh max-w-xl flex-col gap-4 bg-papel px-4 py-6">
            <Head title={`Pedido ${props.numero} — ${props.loja}`} />
            <h1 className="placa text-placa">{props.loja}</h1>
            <Aviso tom="sucesso">
                <p>
                    Pedido <strong className="numeros">{props.numero}</strong> recebido pela loja.
                </p>
            </Aviso>
            {props.levar_na_mesa && (
                <Aviso tom="informacao">
                    <p className="font-semibold">
                        Vamos levar na mesa {props.levar_na_mesa}. Você precisa estar na loja.
                    </p>
                </Aviso>
            )}
            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
                <dt className="font-semibold">Situação</dt>
                <dd aria-live="polite">
                    {prontoParaRetirar
                        ? props.levar_na_mesa
                            ? 'Pronto: a caminho da sua mesa'
                            : 'Pronto: retire no balcão'
                        : props.status
                          ? STATUS[props.status]
                          : 'Recebido pela loja'}
                </dd>
                <dt className="font-semibold">Como recebe</dt>
                <dd>
                    {props.mesa
                        ? `Na mesa ${props.mesa}`
                        : props.levar_na_mesa
                          ? `Levamos na mesa ${props.levar_na_mesa}`
                          : props.tipo_de_entrega === 'entrega'
                            ? 'Entrega'
                            : 'Retirada no balcão'}
                </dd>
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
                {comoPaga(props) && (
                    <>
                        <dt className="font-semibold">Pagamento</dt>
                        <dd>{comoPaga(props)}</dd>
                    </>
                )}
            </dl>
            {props.pix && <PixDoPedido codigo={props.pix} valor={props.total_centavos} />}
            {!props.mesa && localStorage.getItem(chaveDoUltimoPedido(props.link)) && (
                <Link href={`${props.link}?de_novo=1`} className={classesDeBotao('principal')}>
                    Pedir de novo
                </Link>
            )}
            <Link href={props.link} className={classesDeBotao()}>
                Voltar ao cardápio
            </Link>
        </main>
    );
}

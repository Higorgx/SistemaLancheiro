import { Head } from '@inertiajs/react';

import { FiltroDePeriodo } from '@/components/filtro-de-periodo';
import { CabecalhoPagina, Comanda, Vazio } from '@/components/ui';
import { reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface DoEntregador {
    entregador: string;
    entregas: number;
    taxas_centavos: number;
    pedidos_centavos: number;
    a_receber_centavos: number;
    pedidos: { numero: string; entregue_em: string; total_centavos: number; pago: boolean }[];
}

interface Props {
    periodo: { de: string; ate: string };
    entregadores: DoEntregador[];
}

/** Entregas por entregador (D-126): quantas, as taxas, o valor dos pedidos e o que falta receber. */
export default function RelatorioDeEntregadores({ periodo, entregadores }: Props) {
    return (
        <>
            <Head title="Entregas por entregador" />
            <CabecalhoPagina
                titulo="Entregas por entregador"
                apoio="Entregas feitas no período, sem as canceladas. O dia vira às 5 h, como no acerto."
            />
            <div className="flex flex-col gap-8">
                <FiltroDePeriodo rota="/relatorios/entregadores" periodo={periodo} />
                {entregadores.length === 0 ? (
                    <Vazio titulo="Nenhuma entrega no período." />
                ) : (
                    <ul aria-label="Entregadores" className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                        {entregadores.map((linha) => (
                            <li key={linha.entregador}>
                                <Comanda
                                    numero={linha.entregador}
                                    rotulo={`Entregas de ${linha.entregador}`}
                                    cabecalho={
                                        <p className="text-chapa-suave">
                                            {linha.entregas === 1 ? '1 entrega' : `${linha.entregas} entregas`} · taxas{' '}
                                            {reais(linha.taxas_centavos)}
                                        </p>
                                    }
                                    rodape={
                                        <div className="numeros flex flex-col gap-1 font-bold">
                                            <p className="flex justify-between">
                                                <span>Pedidos</span>
                                                <span>{reais(linha.pedidos_centavos)}</span>
                                            </p>
                                            {linha.a_receber_centavos > 0 && (
                                                <p className="flex justify-between text-ketchup">
                                                    <span>Falta receber</span>
                                                    <span>{reais(linha.a_receber_centavos)}</span>
                                                </p>
                                            )}
                                        </div>
                                    }
                                >
                                    <ul className="flex flex-col">
                                        {linha.pedidos.map((pedido) => (
                                            <li key={pedido.numero} className="flex justify-between gap-3 py-1">
                                                <span>
                                                    {pedido.numero} · {pedido.entregue_em}
                                                </span>
                                                <span className="numeros">
                                                    {reais(pedido.total_centavos)}
                                                    {!pedido.pago && ' · a receber'}
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                </Comanda>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </>
    );
}

RelatorioDeEntregadores.layout = naRetaguarda;

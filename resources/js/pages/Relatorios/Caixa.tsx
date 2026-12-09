import { Head } from '@inertiajs/react';

import { FiltroDePeriodo } from '@/components/filtro-de-periodo';
import { CabecalhoPagina, Comanda, Vazio } from '@/components/ui';
import { reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { FORMAS } from '@/pages/Relatorios/Vendas';

interface Fechamento {
    id: number;
    aparelho: string;
    operador: string;
    aberto_em: string;
    fechado_em: string;
    valor_inicial_centavos: number;
    justificativa: string | null;
    formas: { forma: string; registrado_centavos: number; conferido_centavos: number; diferenca_centavos: number }[];
}

interface Props {
    periodo: { de: string; ate: string };
    so_os_meus: boolean;
    fechamentos: Fechamento[];
}

const NOMES: Record<string, string> = { ...FORMAS, cartao: 'Cartão' };

function diferenca(centavos: number) {
    if (centavos === 0) return 'Sem diferença';
    return centavos > 0 ? `Sobra ${reais(centavos)}` : `Falta ${reais(-centavos)}`;
}

/** Relatório de caixa (H88, RF-21 CA2): conferido, sistema e diferença por forma em cada fechamento. */
export default function RelatorioDeCaixa({ periodo, so_os_meus, fechamentos }: Props) {
    return (
        <>
            <Head title="Fechamentos de caixa" />
            <CabecalhoPagina
                titulo="Fechamentos de caixa"
                apoio={so_os_meus ? 'Só os caixas que você fechou.' : 'Todos os caixas fechados no período.'}
            />
            <div className="flex flex-col gap-8">
                <FiltroDePeriodo rota="/relatorios/caixa" periodo={periodo} />
                {fechamentos.length === 0 ? (
                    <Vazio titulo="Nenhum caixa fechado no período." />
                ) : (
                    <ul aria-label="Fechamentos" className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                        {fechamentos.map((fechamento) => (
                            <li key={fechamento.id}>
                                <Comanda
                                    numero={`Caixa ${fechamento.aparelho}`}
                                    rotulo={`Fechamento do caixa ${fechamento.aparelho} de ${fechamento.fechado_em}`}
                                    cabecalho={
                                        <p className="text-chapa-suave">
                                            {fechamento.operador} · aberto {fechamento.aberto_em} · fechado{' '}
                                            {fechamento.fechado_em} · troco inicial{' '}
                                            {reais(fechamento.valor_inicial_centavos)}
                                        </p>
                                    }
                                    rodape={
                                        fechamento.justificativa && (
                                            <p>
                                                <strong>Justificativa:</strong> {fechamento.justificativa}
                                            </p>
                                        )
                                    }
                                >
                                    <table className="numeros w-full text-right">
                                        <thead>
                                            <tr className="border-b border-linha">
                                                <th className="py-1 text-left">Forma</th>
                                                <th>Sistema</th>
                                                <th>Conferido</th>
                                                <th>Diferença</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {fechamento.formas.map((forma) => (
                                                <tr key={forma.forma}>
                                                    <th scope="row" className="py-1 text-left font-normal">
                                                        {NOMES[forma.forma] ?? forma.forma}
                                                    </th>
                                                    <td>{reais(forma.registrado_centavos)}</td>
                                                    <td>{reais(forma.conferido_centavos)}</td>
                                                    <td className={forma.diferenca_centavos < 0 ? 'text-ketchup' : ''}>
                                                        {diferenca(forma.diferenca_centavos)}
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </Comanda>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </>
    );
}

RelatorioDeCaixa.layout = naRetaguarda;

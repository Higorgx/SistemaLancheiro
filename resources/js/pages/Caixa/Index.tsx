import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { useOnline } from '@/conexao';
import { prefixoDoAparelho } from '@/fila';
import { hora, reais } from '@/formatos';
import { naOperacao } from '@/layouts/Operacao';
import { centavos } from '@/pages/Produtos/Index';

interface CaixaAberto {
    id: number;
    aparelho: string;
    operador: string;
    valor_inicial_centavos: number;
    aberto_em: string;
}

export default function Caixa({ caixas }: { caixas: CaixaAberto[] }) {
    const [aparelho] = useState(prefixoDoAparelho);
    const online = useOnline();
    const formulario = useForm({ valor: '' });
    const desteAparelho = caixas.find((caixa) => caixa.aparelho === aparelho);
    const outros = caixas.filter((caixa) => caixa !== desteAparelho);
    const erros = formulario.errors as Record<string, string>;

    const abrir = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({ aparelho, valor_inicial_centavos: centavos(dados.valor) }));
        formulario.post('/caixas', { preserveScroll: true });
    };

    return (
        <>
            <Head title="Caixa" />
            <div className="flex flex-1 flex-col gap-6 p-4 md:p-6">
                <CabecalhoPagina titulo="Caixa" apoio={`Este aparelho: ${aparelho}`} />
                {desteAparelho ? (
                    <section
                        aria-label="Caixa deste aparelho"
                        className="flex max-w-md flex-col gap-2 rounded-ui bg-papel p-4"
                    >
                        <h2 className="text-produto font-bold">Caixa aberto</h2>
                        <p>
                            Aberto por {desteAparelho.operador} às {hora(desteAparelho.aberto_em)}, com{' '}
                            <span className="numeros font-semibold">{reais(desteAparelho.valor_inicial_centavos)}</span>{' '}
                            de valor inicial.
                        </p>
                    </section>
                ) : (
                    <form onSubmit={abrir} className="flex max-w-md flex-col gap-4" aria-label="Abrir caixa">
                        <FocoNoPrimeiroErro erros={erros} />
                        {!online && <Aviso tom="atencao">Sem internet: o caixa só abre com conexão.</Aviso>}
                        {erros.aparelho && <Aviso tom="erro">{erros.aparelho}</Aviso>}
                        <Campo
                            rotulo="Valor inicial (R$)"
                            ajuda="Dinheiro na gaveta ao abrir."
                            value={formulario.data.valor}
                            onChange={(evento) => formulario.setData('valor', evento.target.value)}
                            inputMode="decimal"
                            autoComplete="off"
                            placeholder="0,00"
                            required
                            erro={erros.valor_inicial_centavos}
                        />
                        <Botao
                            type="submit"
                            variante="principal"
                            className="min-h-14 self-start"
                            disabled={!online || formulario.processing}
                        >
                            Abrir caixa
                        </Botao>
                    </form>
                )}
                {outros.length > 0 && (
                    <section aria-labelledby="outros-caixas" className="flex flex-col gap-2">
                        <h2 id="outros-caixas" className="text-produto font-bold">
                            Outros caixas abertos na loja
                        </h2>
                        <ul className="flex flex-col gap-1">
                            {outros.map((caixa) => (
                                <li key={caixa.id}>
                                    Caixa {caixa.aparelho}: {caixa.operador}, desde {hora(caixa.aberto_em)}
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </div>
        </>
    );
}

Caixa.layout = naOperacao;

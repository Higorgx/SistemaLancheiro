import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import {
    conectarBle,
    conectarSerial,
    contextoSeguro,
    ehAparelhoApple,
    temWebBluetooth,
    temWebSerial,
    type ConexaoDeImpressora,
} from '@/bluetooth';
import { Aviso, Botao, CabecalhoPagina } from '@/components/ui';
import { QR, renderizar, type PaginaDeCodigo } from '@/escpos';
import { naRetaguarda } from '@/layouts/Retaguarda';

const PAGINAS: { valor: PaginaDeCodigo; nome: string }[] = [
    { valor: 'sem_acento', nome: 'Sem acento' },
    { valor: 'cp850', nome: 'CP850' },
    { valor: 'cp860', nome: 'CP860' },
];

function cupomDeTeste(pagina: string) {
    return [
        `TESTE - ${pagina}`,
        'Ação, pão, café, você, maçã',
        'ÁÉÍÓÚ ÂÊÔ ÃÕ Ç',
        `${QR}https://lancheiro.app/teste`,
        'Se os acentos saíram certos,',
        'use esta página de código.',
    ].join('\n');
}

function Disponivel({ nome, sim }: { nome: string; sim: boolean }) {
    return (
        <li className="flex justify-between gap-4">
            <span>{nome}</span>
            <strong className={sim ? '' : 'text-ketchup'}>{sim ? 'Disponível' : 'Não disponível'}</strong>
        </li>
    );
}

/**
 * Teste da impressora Bluetooth do aparelho, sem app: conecta por Web Serial (Bluetooth clássico) ou
 * Web Bluetooth (BLE) e imprime um cupom em cada página de código, para ver qual acerta os acentos.
 */
export default function TesteBluetooth() {
    const [conexao, setConexao] = useState<ConexaoDeImpressora | null>(null);
    const [situacao, setSituacao] = useState<{ tom: 'sucesso' | 'erro'; texto: string } | null>(null);
    const [ocupado, setOcupado] = useState(false);

    const tentar = async (acao: () => Promise<void>) => {
        setOcupado(true);
        setSituacao(null);
        try {
            await acao();
        } catch (erro) {
            const texto = erro instanceof Error ? `${erro.name}: ${erro.message}` : String(erro);
            setSituacao({ tom: 'erro', texto });
        } finally {
            setOcupado(false);
        }
    };
    const conectar = (como: () => Promise<ConexaoDeImpressora>) =>
        tentar(async () => {
            await conexao?.fechar().catch(() => undefined);
            const nova = await como();
            setConexao(nova);
            setSituacao({
                tom: 'sucesso',
                texto: `Conectado: ${nova.nome} (${nova.tipo === 'ble' ? 'BLE' : 'serial'}).`,
            });
        });
    const imprimir = (paginas: PaginaDeCodigo[]) =>
        tentar(async () => {
            if (!conexao) return;
            for (const pagina of paginas) {
                const nome = PAGINAS.find((outra) => outra.valor === pagina)?.nome ?? pagina;
                await conexao.enviar(renderizar(cupomDeTeste(nome), pagina));
            }
            setSituacao({ tom: 'sucesso', texto: 'Enviado. Confira o papel.' });
        });

    return (
        <>
            <Head title="Teste de impressora Bluetooth" />
            <CabecalhoPagina
                titulo="Teste de impressora Bluetooth"
                apoio="Imprime direto deste aparelho, sem app. Funciona no Chrome do Android e no Chrome ou Edge do computador; no iPhone e no iPad, não."
            />
            <div className="flex max-w-xl flex-col gap-6">
                <section aria-labelledby="navegador" className="flex flex-col gap-2">
                    <h2 id="navegador" className="placa text-secao">
                        Este navegador
                    </h2>
                    <ul className="flex flex-col gap-1">
                        <Disponivel nome="Contexto seguro (HTTPS ou localhost)" sim={contextoSeguro()} />
                        <Disponivel nome="Web Serial (Bluetooth clássico)" sim={temWebSerial()} />
                        <Disponivel nome="Web Bluetooth (BLE)" sim={temWebBluetooth()} />
                    </ul>
                    {ehAparelhoApple() ? (
                        <Aviso tom="atencao">
                            <p>
                                No iPhone e no iPad a impressão Bluetooth pelo navegador não funciona: a Apple não
                                libera o Bluetooth para páginas, em nenhum navegador. Nesta loja, imprima pelo agente de
                                impressão no computador do caixa ou numa impressora de rede.
                            </p>
                        </Aviso>
                    ) : (
                        !temWebSerial() &&
                        !temWebBluetooth() &&
                        contextoSeguro() && (
                            <Aviso tom="atencao">
                                <p>
                                    Este navegador não tem Bluetooth para páginas. Use o Chrome no Android ou o Chrome
                                    ou o Edge no computador; ou imprima pelo agente de impressão.
                                </p>
                            </Aviso>
                        )
                    )}
                    {!ehAparelhoApple() && !contextoSeguro() && (
                        <Aviso tom="erro">
                            <p>
                                Sem HTTPS o navegador esconde o Bluetooth. Abra pelo endereço com HTTPS ou libere este
                                endereço em chrome://flags, na opção "Insecure origins treated as secure".
                            </p>
                        </Aviso>
                    )}
                </section>

                <section aria-labelledby="conectar" className="flex flex-col gap-3">
                    <h2 id="conectar" className="placa text-secao">
                        Conectar
                    </h2>
                    <p className="text-chapa-suave">
                        Pareie a impressora nas configurações de Bluetooth do aparelho antes. A maioria das 58 mm
                        baratas (MPT-II, Knup) é Bluetooth clássico: tente a serial primeiro.
                    </p>
                    <div className="flex flex-wrap gap-3">
                        <Botao disabled={ocupado || !temWebSerial()} onClick={() => conectar(conectarSerial)}>
                            Conectar por Bluetooth (serial)
                        </Botao>
                        <Botao disabled={ocupado || !temWebBluetooth()} onClick={() => conectar(conectarBle)}>
                            Conectar por Bluetooth (BLE)
                        </Botao>
                    </div>
                </section>

                <section aria-labelledby="imprimir" className="flex flex-col gap-3">
                    <h2 id="imprimir" className="placa text-secao">
                        Imprimir
                    </h2>
                    <p className="text-chapa-suave">
                        "Imprimir teste" sai em três cupons, um por página de código, com acentos, QR Code e corte.
                    </p>
                    <div className="flex flex-wrap gap-3">
                        <Botao
                            variante="principal"
                            disabled={ocupado || !conexao}
                            onClick={() => imprimir(PAGINAS.map((pagina) => pagina.valor))}
                        >
                            Imprimir teste
                        </Botao>
                        {PAGINAS.map((pagina) => (
                            <Botao
                                key={pagina.valor}
                                disabled={ocupado || !conexao}
                                onClick={() => imprimir([pagina.valor])}
                            >
                                Só {pagina.nome}
                            </Botao>
                        ))}
                    </div>
                </section>

                {situacao && (
                    <Aviso tom={situacao.tom}>
                        <p className="break-words">{situacao.texto}</p>
                    </Aviso>
                )}
                <Link href="/impressoras" className="underline underline-offset-4">
                    Voltar para Impressoras
                </Link>
            </div>
        </>
    );
}

TesteBluetooth.layout = naRetaguarda;

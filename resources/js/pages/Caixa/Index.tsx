import { Head, router, usePage, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { useEffect, useState } from 'react';

import { previsto, ReceberPedido, type PedidoAReceber } from '@/components/receber-pedido';
import { avisar, Confirmacao } from '@/components/retorno';
import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { useOnline } from '@/conexao';
import { prefixoDoAparelho, proximaSequencia, registrarEvento, usePendentes } from '@/fila';
import { hora, reais } from '@/formatos';
import { naOperacao } from '@/layouts/Operacao';
import { centavos } from '@/pages/Produtos/Index';

interface CaixaAberto {
    id: number;
    usuario_id: number;
    aparelho: string;
    operador: string;
    valor_inicial_centavos: number;
    aberto_em: string;
}

interface Movimento {
    id: number;
    caixa_id: number;
    tipo: 'sangria' | 'suprimento';
    valor_centavos: number;
    motivo: string;
    operador: string;
    feito_no_aparelho_em: string;
}

const NOME = { sangria: 'Sangria', suprimento: 'Suprimento' } as const;

/** Sangria e suprimento entram pela fila do aparelho: funcionam sem internet (H37, RF-23 CA3). */
function Movimentar({ aparelho }: { aparelho: string }) {
    const { props } = usePage();
    const [tipo, setTipo] = useState<Movimento['tipo']>('sangria');
    const [valor, setValor] = useState('');
    const [motivo, setMotivo] = useState('');
    const [erros, setErros] = useState<Record<string, string>>({});
    const [salvando, setSalvando] = useState(false);

    const registrar = async (evento: FormEvent) => {
        evento.preventDefault();
        if (salvando) return;
        const loja = props.auth.loja?.id;
        const usuario = props.auth.usuario?.id;
        const centavosInformados = centavos(valor);
        const novos: Record<string, string> = {};
        if (!centavosInformados) novos.valor = 'Informe um valor maior que zero.';
        if (!motivo.trim()) novos.motivo = 'Informe o motivo.';
        setErros(novos);
        if (Object.keys(novos).length > 0 || loja === undefined || usuario === undefined) return;

        setSalvando(true);
        try {
            await registrarEvento({
                id: crypto.randomUUID(),
                loja,
                usuario,
                tipo: 'movimento_caixa',
                aparelho,
                sequencia: proximaSequencia(),
                estado: 'pendente',
                criado_em: new Date().toISOString(),
                dados: { tipo, valor_centavos: centavosInformados, motivo: motivo.trim() },
            });
        } finally {
            setSalvando(false);
        }
        setValor('');
        setMotivo('');
        avisar(`${NOME[tipo]} de ${reais(centavosInformados ?? 0)} registrad${tipo === 'sangria' ? 'a' : 'o'}.`);
    };

    return (
        <form onSubmit={registrar} aria-label="Sangria ou suprimento" className="flex max-w-md flex-col gap-4">
            <FocoNoPrimeiroErro erros={erros} />
            <fieldset className="flex flex-col gap-2">
                <legend className="font-semibold">Movimento</legend>
                <div className="flex gap-2">
                    {(['sangria', 'suprimento'] as const).map((opcao) => (
                        <label
                            key={opcao}
                            className="flex min-h-11 flex-1 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-chapa-suave px-3 has-checked:border-chapa"
                        >
                            <input
                                type="radio"
                                name="tipo"
                                checked={tipo === opcao}
                                onChange={() => setTipo(opcao)}
                                className="size-5 accent-(--color-chapa)"
                            />
                            {NOME[opcao]}
                        </label>
                    ))}
                </div>
                <p className="text-apoio text-chapa-suave">
                    Sangria tira dinheiro da gaveta; suprimento põe dinheiro para troco.
                </p>
            </fieldset>
            <Campo
                rotulo="Valor (R$)"
                value={valor}
                onChange={(evento) => setValor(evento.target.value)}
                inputMode="decimal"
                autoComplete="off"
                placeholder="0,00"
                erro={erros.valor}
            />
            <Campo
                rotulo="Motivo"
                value={motivo}
                onChange={(evento) => setMotivo(evento.target.value)}
                maxLength={140}
                autoComplete="off"
                placeholder="Ex.: depósito no banco"
                erro={erros.motivo}
            />
            <Botao type="submit" className="min-h-14 self-start" disabled={salvando}>
                Registrar {NOME[tipo].toLowerCase()}
            </Botao>
        </form>
    );
}

interface PixAConfirmar {
    venda: string;
    numero: string;
    valor_centavos: number;
}

interface Registrado {
    caixa_id: number;
    dinheiro: number;
    cartao: number;
    /** Pix pela chave: o confirmado e o que falta confirmar (H102). */
    pix_chave: { registrado: number; teve_pix: boolean; a_confirmar: PixAConfirmar[] };
}

/**
 * Vendas com Pix pela chave ainda não confirmado, em destaque (H102 CA3). A confirmação vai pela fila
 * do aparelho, com quem e quando (CA2).
 */
function PixAConfirmarNoCaixa({ aparelho, vendas }: { aparelho: string; vendas: PixAConfirmar[] }) {
    const { props } = usePage();
    const [confirmados, setConfirmados] = useState<string[]>([]);
    const visiveis = vendas.filter((venda) => !confirmados.includes(venda.venda));
    if (visiveis.length === 0) return null;

    const confirmar = async (venda: PixAConfirmar) => {
        const loja = props.auth.loja?.id;
        const usuario = props.auth.usuario?.id;
        if (loja === undefined || usuario === undefined) return;
        try {
            await registrarEvento({
                id: crypto.randomUUID(),
                loja,
                usuario,
                tipo: 'pix_confirmado',
                aparelho,
                sequencia: proximaSequencia(),
                estado: 'pendente',
                criado_em: new Date().toISOString(),
                dados: { venda: venda.venda },
            });
            setConfirmados((atuais) => [...atuais, venda.venda]);
            avisar(`Pix do pedido ${venda.numero} confirmado.`);
        } catch {
            avisar('Não deu para gravar a confirmação neste aparelho. Tente de novo.', 'erro');
        }
    };

    return (
        <section aria-labelledby="pix-a-confirmar" className="flex max-w-md flex-col gap-3 rounded-ui bg-papel p-4">
            <h2 id="pix-a-confirmar" className="text-produto font-bold">
                Pix a confirmar
            </h2>
            <Aviso tom="atencao">
                O sistema não sabe se estes Pix caíram. Confira no aplicativo do banco antes de tocar em Confirmar
                recebimento.
            </Aviso>
            <ul aria-label="Vendas com Pix a confirmar" className="flex flex-col gap-2">
                {visiveis.map((venda) => (
                    <li key={venda.venda} className="flex items-center justify-between gap-3">
                        <span>
                            Pedido {venda.numero}:{' '}
                            <span className="numeros font-semibold">{reais(venda.valor_centavos)}</span>
                        </span>
                        <Botao
                            aria-label={`Confirmar recebimento do pedido ${venda.numero}`}
                            onClick={() => void confirmar(venda)}
                        >
                            Confirmar recebimento
                        </Botao>
                    </li>
                ))}
            </ul>
        </section>
    );
}

function diferenca(conferido: number | null, registrado: number): string {
    if (conferido === null) return 'A conferir';
    const valor = conferido - registrado;
    if (valor === 0) return 'Sem diferença';
    return valor > 0 ? `Sobra ${reais(valor)}` : `Falta ${reais(-valor)}`;
}

/** Falta em vermelho, sobra em amarelo (H111 CA2); o texto diz qual é, a cor só reforça. */
function corDaDiferenca(conferido: number | null, registrado: number): string {
    if (conferido === null || conferido === registrado) return '';
    return conferido < registrado ? 'text-ketchup' : 'text-mostarda-escura';
}

/** Fechamento (H39): conferido por forma ao lado do registrado; só com a fila do aparelho vazia. */
function Fechar({ caixa, registrado, pendentes }: { caixa: number; registrado: Registrado; pendentes: number }) {
    const online = useOnline();
    const formulario = useForm({ dinheiro: '', cartao: '', pix_chave: '', justificativa: '' });
    const [conferindo, setConferindo] = useState(false);
    const erros = formulario.errors as Record<string, string>;
    const pix = registrado.pix_chave;
    const linhas = [
        { campo: 'dinheiro', rotulo: 'Dinheiro na gaveta (R$)', registrado: registrado.dinheiro },
        { campo: 'cartao', rotulo: 'Comprovantes de cartão (R$)', registrado: registrado.cartao },
        // Forma própria, separada do Pix automático; só aparece em caixa que teve Pix (H102 CA4).
        ...(pix.teve_pix
            ? [
                  {
                      campo: 'pix_chave',
                      rotulo: 'Pix pela chave no extrato do banco (R$)',
                      registrado: pix.registrado,
                  } as const,
              ]
            : []),
    ] as const;
    const conferido = (campo: (typeof linhas)[number]['campo']) => centavos(formulario.data[campo]);
    const temDiferenca = linhas.some((linha) => {
        const valor = conferido(linha.campo);
        return valor !== null && valor !== linha.registrado;
    });

    // Fechar não tem volta: antes, o resumo do conferido e da diferença (H111 CA1).
    const conferir = (evento: FormEvent) => {
        evento.preventDefault();
        setConferindo(true);
    };

    const fechar = () => {
        setConferindo(false);
        formulario.transform((dados) => ({
            dinheiro_conferido_centavos: centavos(dados.dinheiro),
            cartao_conferido_centavos: centavos(dados.cartao),
            pix_chave_conferido_centavos: pix.teve_pix ? centavos(dados.pix_chave) : null,
            pendentes,
            justificativa: temDiferenca ? dados.justificativa : '',
        }));
        formulario.post(`/caixas/${caixa}/fechamento`, { preserveScroll: true });
    };

    return (
        <form onSubmit={conferir} aria-label="Fechar caixa" className="flex max-w-md flex-col gap-4">
            <h2 className="text-produto font-bold">Fechar caixa</h2>
            <FocoNoPrimeiroErro erros={erros} />
            {!online && <Aviso tom="atencao">Sem internet: o caixa só fecha com conexão.</Aviso>}
            {pendentes > 0 && (
                <Aviso tom="atencao">
                    {pendentes === 1 ? 'Há 1 venda' : `Há ${pendentes} vendas`} a sincronizar neste aparelho. O caixa
                    fecha quando a fila esvaziar.
                </Aviso>
            )}
            {erros.pendentes && <Aviso tom="erro">{erros.pendentes}</Aviso>}
            {pix.a_confirmar.length > 0 && (
                <Aviso tom="atencao">
                    <p className="font-semibold">Pix não confirmado: não entra no registrado.</p>
                    <ul aria-label="Pix não confirmado no fechamento">
                        {pix.a_confirmar.map((venda) => (
                            <li key={venda.venda}>
                                Pedido {venda.numero}: <span className="numeros">{reais(venda.valor_centavos)}</span>
                            </li>
                        ))}
                    </ul>
                </Aviso>
            )}
            {linhas.map((linha) => (
                <div key={linha.campo} className="flex flex-col gap-1">
                    <Campo
                        rotulo={linha.rotulo}
                        value={formulario.data[linha.campo]}
                        onChange={(evento) => formulario.setData(linha.campo, evento.target.value)}
                        inputMode="decimal"
                        autoComplete="off"
                        placeholder="0,00"
                        erro={erros[`${linha.campo}_conferido_centavos`]}
                    />
                    <p className="flex justify-between text-apoio">
                        <span>
                            Registrado: <span className="numeros font-semibold">{reais(linha.registrado)}</span>
                        </span>
                        <span className={`font-semibold ${corDaDiferenca(conferido(linha.campo), linha.registrado)}`}>
                            {diferenca(conferido(linha.campo), linha.registrado)}
                        </span>
                    </p>
                </div>
            ))}
            {temDiferenca && (
                <Campo
                    rotulo="Justificativa da diferença"
                    value={formulario.data.justificativa}
                    onChange={(evento) => formulario.setData('justificativa', evento.target.value)}
                    maxLength={280}
                    autoComplete="off"
                    erro={erros.justificativa}
                />
            )}
            <Botao
                type="submit"
                variante="principal"
                className="min-h-14 self-start"
                disabled={!online || pendentes > 0 || formulario.processing}
            >
                Fechar caixa
            </Botao>
            <Confirmacao
                aberta={conferindo}
                aoMudar={setConferindo}
                titulo="Fechar o caixa?"
                confirmar="Fechar o caixa"
                cancelar="Voltar e conferir"
                aoConfirmar={fechar}
            >
                <dl aria-label="Resumo do fechamento" className="flex flex-col gap-2">
                    {linhas.map((linha) => (
                        <div key={linha.campo} className="flex flex-wrap justify-between gap-x-4">
                            <dt>{linha.rotulo.replace(' (R$)', '')}</dt>
                            <dd className="numeros">
                                {reais(conferido(linha.campo) ?? 0)} de {reais(linha.registrado)} ·{' '}
                                <span
                                    className={`font-semibold ${corDaDiferenca(conferido(linha.campo), linha.registrado)}`}
                                >
                                    {diferenca(conferido(linha.campo), linha.registrado)}
                                </span>
                            </dd>
                        </div>
                    ))}
                </dl>
                <p className="mt-3">Depois de fechado, o caixa não reabre.</p>
            </Confirmacao>
        </form>
    );
}

/** Retiradas que ainda não saíram do balcão (D-125): recebe o que falta e marca "Retirado". */
function Retiradas({ retiradas }: { retiradas: PedidoAReceber[] }) {
    const erro = (usePage().props.errors as Record<string, string>).forma;
    return (
        <section aria-labelledby="retiradas" className="flex max-w-xl flex-col gap-3">
            <h2 id="retiradas" className="text-produto font-bold">
                Retiradas
            </h2>
            {erro && <Aviso tom="erro">{erro}</Aviso>}
            {retiradas.length === 0 ? (
                <p className="text-chapa-suave">Nenhuma retirada esperando o cliente.</p>
            ) : (
                <ul aria-label="Retiradas" className="flex flex-col gap-3">
                    {retiradas.map((retirada) => (
                        <li key={retirada.id} className="flex flex-col gap-2 rounded-ui bg-papel p-4">
                            <p className="flex flex-wrap items-baseline justify-between gap-2">
                                <span className="text-produto font-bold">
                                    Pedido {retirada.numero}
                                    {retirada.nome && ` · ${retirada.nome}`}
                                    {retirada.levar_na_mesa && ` · levar na mesa ${retirada.levar_na_mesa}`}
                                </span>
                                <span className={retirada.pronto ? 'font-semibold text-alface' : 'text-chapa-suave'}>
                                    {retirada.pronto ? 'Pronto' : 'Em preparo'}
                                </span>
                            </p>
                            {previsto(retirada) && <p className="text-chapa-suave">{previsto(retirada)}</p>}
                            <ReceberPedido
                                acao={`/retiradas/${retirada.id}`}
                                pedido={retirada}
                                rotulo={
                                    retirada.levar_na_mesa
                                        ? 'Receber'
                                        : retirada.falta_centavos > 0
                                          ? 'Receber e marcar retirado'
                                          : 'Marcar retirado'
                                }
                            />
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

export default function Caixa({
    caixas,
    movimentos,
    registrados,
    opera_qualquer_caixa,
    retiradas,
}: {
    caixas: CaixaAberto[];
    movimentos: Movimento[];
    registrados: Registrado[];
    /** Proprietário e Gerente operam qualquer caixa; os outros, só o que abriram (H40). */
    opera_qualquer_caixa: boolean;
    /** Retiradas do PDV e do cardápio que o cliente ainda não levou (D-125). */
    retiradas: PedidoAReceber[];
}) {
    const { props } = usePage();
    const [aparelho] = useState(prefixoDoAparelho);
    const online = useOnline();
    const formulario = useForm({ valor: '' });
    const desteAparelho = caixas.find((caixa) => caixa.aparelho === aparelho);
    const outros = caixas.filter((caixa) => caixa !== desteAparelho);
    const erros = formulario.errors as Record<string, string>;
    const pendentes = usePendentes();
    const doCaixa = movimentos.filter((movimento) => movimento.caixa_id === desteAparelho?.id);
    const registrado = registrados.find((caixa) => caixa.caixa_id === desteAparelho?.id);
    const podeOperar = opera_qualquer_caixa || desteAparelho?.usuario_id === props.auth.usuario?.id;

    // O movimento subiu pela fila: a lista vem de novo do servidor.
    useEffect(() => {
        if (online) router.reload({ only: ['movimentos', 'registrados', 'retiradas'] });
    }, [pendentes, online]);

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
                    <>
                        <section
                            aria-label="Caixa deste aparelho"
                            className="flex max-w-md flex-col gap-2 rounded-ui bg-papel p-4"
                        >
                            <h2 className="text-produto font-bold">Caixa aberto</h2>
                            <p>
                                Aberto por {desteAparelho.operador} às {hora(desteAparelho.aberto_em)}, com{' '}
                                <span className="numeros font-semibold">
                                    {reais(desteAparelho.valor_inicial_centavos)}
                                </span>{' '}
                                de valor inicial.
                            </p>
                        </section>
                        {podeOperar ? (
                            <Movimentar aparelho={aparelho} />
                        ) : (
                            <Aviso tom="informacao">
                                Só quem abriu este caixa, o gerente ou o proprietário registram sangria e suprimento,
                                recebem e fecham.
                            </Aviso>
                        )}
                        {doCaixa.length > 0 && (
                            <section aria-labelledby="movimentos" className="flex max-w-md flex-col gap-2">
                                <h2 id="movimentos" className="text-produto font-bold">
                                    Movimentos deste caixa
                                </h2>
                                <ul className="flex flex-col gap-1">
                                    {doCaixa.map((movimento) => (
                                        <li key={movimento.id}>
                                            {NOME[movimento.tipo]} de{' '}
                                            <span className="numeros font-semibold">
                                                {reais(movimento.valor_centavos)}
                                            </span>
                                            : {movimento.motivo} ({movimento.operador},{' '}
                                            {hora(movimento.feito_no_aparelho_em)})
                                        </li>
                                    ))}
                                </ul>
                            </section>
                        )}
                        {podeOperar && <Retiradas retiradas={retiradas} />}
                        {registrado && podeOperar && (
                            <PixAConfirmarNoCaixa aparelho={aparelho} vendas={registrado.pix_chave.a_confirmar} />
                        )}
                        {registrado && podeOperar && (
                            <Fechar caixa={desteAparelho.id} registrado={registrado} pendentes={pendentes} />
                        )}
                    </>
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

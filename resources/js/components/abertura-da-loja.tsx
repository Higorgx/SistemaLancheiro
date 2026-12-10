import { router, usePage } from '@inertiajs/react';
import * as Menu from '@radix-ui/react-dropdown-menu';
import { ChevronDown, Clock, DoorClosed, DoorOpen, Pause, Play } from 'lucide-react';
import { useState } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Botao, Campo } from '@/components/ui';

// Tipo, não interface: o Inertia só manda no corpo objetos com assinatura de índice.
export type Horario = { dia: number; abre: string; fecha: string };

const DIAS = ['Domingo', 'Segunda', 'Terça', 'Quarta', 'Quinta', 'Sexta', 'Sábado'];
const opcoes = { preserveScroll: true };

interface Acao {
    titulo: string;
    texto: string;
    confirmar: string;
    variante: 'principal' | 'confirmar-destrutivo';
    executar: () => void;
}

const ABRIR: Omit<Acao, 'executar'> = {
    titulo: 'Abrir a loja agora?',
    texto: 'O cardápio passa a aceitar pedidos na hora.',
    confirmar: 'Abrir a loja',
    variante: 'principal',
};
const FECHAR: Omit<Acao, 'executar'> = {
    titulo: 'Fechar a loja agora?',
    texto: 'O cardápio para de aceitar pedidos até alguém abrir de novo. Pedido da mesa continua.',
    confirmar: 'Fechar a loja',
    variante: 'confirmar-destrutivo',
};

/** Pede confirmação antes de abrir, fechar, pausar ou retomar (H180 CA4). */
function useConfirmacao() {
    const [acao, setAcao] = useState<Acao | null>(null);
    const dialogo = (
        <Confirmacao
            aberta={acao !== null}
            aoMudar={(aberta) => !aberta && setAcao(null)}
            titulo={acao?.titulo ?? ''}
            confirmar={acao?.confirmar ?? ''}
            cancelar="Voltar"
            variante={acao?.variante}
            aoConfirmar={() => {
                acao?.executar();
                setAcao(null);
            }}
        >
            <p>{acao?.texto}</p>
        </Confirmacao>
    );
    return { pedir: setAcao, dialogo };
}

const abrir = () => router.post('/abertura', {}, opcoes);
const fechar = () => router.delete('/abertura', opcoes);
const pausar = (minutos?: number) => router.post('/cardapio-digital/pausa', minutos ? { minutos } : {}, opcoes);
const retomar = () => router.delete('/cardapio-digital/pausa', opcoes);

const ITEM =
    'flex min-h-11 cursor-pointer items-center gap-3 rounded-ui px-3 font-semibold outline-none select-none data-highlighted:bg-balcao';

/**
 * Situação da loja no topo de toda tela (H180 CA3): aberta, fechada ou pausada, com as ações de
 * emergência à mão. Cada ação pede confirmação.
 */
export function EstadoDaLoja() {
    const { funcionamento, permissoes } = usePage().props.auth;
    const { pedir, dialogo } = useConfirmacao();
    if (!funcionamento) return null;
    const pode = permissoes.includes('produtos_editar');
    const manual = funcionamento.modo === 'manual';
    const rotulo = funcionamento.pausado ? 'Pausada' : funcionamento.aberto ? 'Aberta' : 'Fechada';
    const cor = funcionamento.pausado
        ? 'bg-mostarda text-sobre-mostarda'
        : funcionamento.aberto
          ? 'bg-papel text-alface'
          : 'bg-ketchup text-sobre-ketchup';

    return (
        <>
            <Menu.Root>
                <Menu.Trigger
                    data-funcionamento={rotulo.toLowerCase()}
                    className={`pressiona inline-flex min-h-11 items-center gap-2 rounded-ui px-3 font-semibold ring-1 ring-linha ${cor}`}
                >
                    <span className="sr-only">Loja: </span>
                    {rotulo}
                    <ChevronDown aria-hidden className="size-4" />
                </Menu.Trigger>
                <Menu.Portal>
                    <Menu.Content
                        align="end"
                        sideOffset={6}
                        className="z-50 min-w-64 rounded-ui bg-elevada p-1 text-chapa ring-1 ring-linha data-[state=closed]:animate-sai data-[state=open]:animate-entra"
                    >
                        <Menu.Label className="px-3 py-2 font-semibold">{funcionamento.texto}.</Menu.Label>
                        {pode && (
                            <>
                                <Menu.Separator className="my-1 h-px bg-linha" />
                                {funcionamento.pausado ? (
                                    <Menu.Item
                                        className={ITEM}
                                        onSelect={() =>
                                            pedir({
                                                titulo: 'Retomar os pedidos?',
                                                texto: 'O cardápio volta a aceitar pedidos, se a loja estiver aberta.',
                                                confirmar: 'Retomar pedidos',
                                                variante: 'principal',
                                                executar: retomar,
                                            })
                                        }
                                    >
                                        <Play aria-hidden className="size-4" />
                                        Retomar pedidos
                                    </Menu.Item>
                                ) : (
                                    <>
                                        {manual &&
                                            (funcionamento.aberto ? (
                                                <Menu.Item
                                                    className={ITEM}
                                                    onSelect={() => pedir({ ...FECHAR, executar: fechar })}
                                                >
                                                    <DoorClosed aria-hidden className="size-4" />
                                                    Fechar a loja
                                                </Menu.Item>
                                            ) : (
                                                <Menu.Item
                                                    className={ITEM}
                                                    onSelect={() => pedir({ ...ABRIR, executar: abrir })}
                                                >
                                                    <DoorOpen aria-hidden className="size-4" />
                                                    Abrir a loja
                                                </Menu.Item>
                                            ))}
                                        {[
                                            { minutos: 30, nome: 'Pausar 30 min' },
                                            { minutos: 60, nome: 'Pausar 1 h' },
                                            { minutos: undefined, nome: 'Pausar até eu voltar' },
                                        ].map(({ minutos, nome }) => (
                                            <Menu.Item
                                                key={nome}
                                                className={ITEM}
                                                onSelect={() =>
                                                    pedir({
                                                        titulo: `${nome}?`,
                                                        texto: minutos
                                                            ? `O cardápio para de aceitar pedidos por ${minutos === 30 ? '30 minutos' : '1 hora'} e volta sozinho.`
                                                            : 'O cardápio para de aceitar pedidos até alguém retomar.',
                                                        confirmar: nome,
                                                        variante: 'confirmar-destrutivo',
                                                        executar: () => pausar(minutos),
                                                    })
                                                }
                                            >
                                                <Pause aria-hidden className="size-4" />
                                                {nome}
                                            </Menu.Item>
                                        ))}
                                    </>
                                )}
                            </>
                        )}
                        {permissoes.includes('configuracao') && (
                            <>
                                <Menu.Separator className="my-1 h-px bg-linha" />
                                <Menu.Item
                                    className={ITEM}
                                    onSelect={() => router.visit('/configuracoes#horario-de-abertura')}
                                >
                                    <Clock aria-hidden className="size-4" />
                                    Horários e modo de abertura
                                </Menu.Item>
                            </>
                        )}
                    </Menu.Content>
                </Menu.Portal>
            </Menu.Root>
            {dialogo}
        </>
    );
}

/** Horário por dia da semana (H120). Sem nenhum, o cardápio fica sempre aberto. */
function HorarioDeFuncionamento({ inicial }: { inicial: Horario[] }) {
    const [horarios, setHorarios] = useState(inicial);
    const [salvando, setSalvando] = useState(false);
    const erros = usePage().props.errors as Record<string, string>;
    const mudar = (indice: number, campo: 'abre' | 'fecha', valor: string) =>
        setHorarios((atuais) => atuais.map((horario, i) => (i === indice ? { ...horario, [campo]: valor } : horario)));
    return (
        <section aria-labelledby="horario" className="flex flex-col gap-3">
            <h3 id="horario" className="font-semibold">
                Dias e horários
            </h3>
            <p className="text-chapa-suave">
                Sem horário, o cardápio fica sempre aberto. Fechar antes de abrir passa da meia-noite (18:00 às 02:00).
                Pedido da mesa não segue o horário.
            </p>
            <ul className="flex flex-col gap-3">
                {DIAS.map((nome, dia) => (
                    <li key={nome} className="flex flex-col gap-2 border-b border-linha pb-3">
                        <span className="font-semibold">{nome}</span>
                        {horarios.map((horario, indice) =>
                            horario.dia !== dia ? null : (
                                <div key={indice} className="flex flex-wrap items-end gap-3">
                                    <Campo
                                        rotulo={`${nome}: abre`}
                                        type="time"
                                        value={horario.abre}
                                        onChange={(evento) => mudar(indice, 'abre', evento.target.value)}
                                        erro={erros[`horarios.${indice}.abre`]}
                                    />
                                    <Campo
                                        rotulo={`${nome}: fecha`}
                                        type="time"
                                        value={horario.fecha}
                                        onChange={(evento) => mudar(indice, 'fecha', evento.target.value)}
                                        erro={erros[`horarios.${indice}.fecha`]}
                                    />
                                    <Botao
                                        aria-label={`Tirar o horário de ${nome} das ${horario.abre}`}
                                        onClick={() => setHorarios((atuais) => atuais.filter((_, i) => i !== indice))}
                                    >
                                        Tirar
                                    </Botao>
                                </div>
                            ),
                        )}
                        <button
                            type="button"
                            className="self-start font-semibold underline"
                            onClick={() => setHorarios((atuais) => [...atuais, { dia, abre: '18:00', fecha: '23:00' }])}
                        >
                            Incluir horário de {nome.toLowerCase()}
                        </button>
                    </li>
                ))}
            </ul>
            {erros.horarios && <p className="text-ketchup">{erros.horarios}</p>}
            <Botao
                variante="principal"
                className="self-start"
                disabled={salvando}
                onClick={() =>
                    router.put(
                        '/cardapio-digital/horarios',
                        { horarios },
                        { ...opcoes, onStart: () => setSalvando(true), onFinish: () => setSalvando(false) },
                    )
                }
            >
                Salvar horário
            </Botao>
        </section>
    );
}

/** Abertura da loja em Configurações (H180 CA1 e CA2): automática pelos horários ou manual. */
export function AberturaDaLoja({ modo, horarios }: { modo: 'automatica' | 'manual'; horarios: Horario[] }) {
    const { funcionamento } = usePage().props.auth;
    const { pedir, dialogo } = useConfirmacao();
    return (
        <section
            id="horario-de-abertura"
            aria-labelledby="titulo-abertura"
            className="mt-8 flex max-w-xl scroll-mt-20 flex-col gap-5"
        >
            <h2 id="titulo-abertura" className="text-produto font-bold">
                Abertura da loja
            </h2>
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-2 font-semibold">Como a loja abre para pedidos do cardápio</legend>
                {(
                    [
                        {
                            valor: 'automatica',
                            nome: 'Automática',
                            explica: 'Abre e fecha sozinha nos dias e horários abaixo.',
                        },
                        { valor: 'manual', nome: 'Manual', explica: 'Abre e fecha só quando alguém aperta o botão.' },
                    ] as const
                ).map((opcao) => (
                    <label key={opcao.valor} className="flex min-h-12 cursor-pointer items-start gap-3 py-1">
                        <input
                            type="radio"
                            name="abertura"
                            value={opcao.valor}
                            checked={modo === opcao.valor}
                            onChange={() => router.put('/configuracoes/abertura', { modo: opcao.valor }, opcoes)}
                            className="mt-1 size-5 accent-(--color-chapa)"
                        />
                        <span className="flex flex-col">
                            <span className="font-semibold">{opcao.nome}</span>
                            <span className="text-apoio text-chapa-suave">{opcao.explica}</span>
                        </span>
                    </label>
                ))}
            </fieldset>
            {funcionamento && (
                <p role="status" className="font-semibold">
                    Agora: {funcionamento.texto}.
                </p>
            )}
            {modo === 'manual' ? (
                funcionamento?.aberto ? (
                    <Botao className="self-start" onClick={() => pedir({ ...FECHAR, executar: fechar })}>
                        Fechar a loja
                    </Botao>
                ) : (
                    <Botao
                        variante="principal"
                        className="self-start"
                        disabled={funcionamento?.pausado}
                        onClick={() => pedir({ ...ABRIR, executar: abrir })}
                    >
                        Abrir a loja
                    </Botao>
                )
            ) : (
                <HorarioDeFuncionamento inicial={horarios} />
            )}
            {dialogo}
        </section>
    );
}

import { Form, Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { QrCode } from '@/components/qr-code';
import { Aviso, Botao, CabecalhoPagina, Campo } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

// Tipo, não interface: o Inertia só manda no corpo objetos com assinatura de índice.
type Horario = { dia: number; abre: string; fecha: string };

interface Props {
    publicado: boolean;
    link: string;
    horarios: Horario[];
    funcionamento: { aberto: boolean; texto: string };
    pausado: boolean;
    /** Só para quem mexe na configuração da loja (H147). */
    limites: { por_ip: number; por_loja: number } | null;
}

const DIAS = ['Domingo', 'Segunda', 'Terça', 'Quarta', 'Quinta', 'Sexta', 'Sábado'];
const opcoes = { preserveScroll: true };

/** Horário por dia da semana (H120). Sem nenhum, o cardápio fica sempre aberto. */
function HorarioDeFuncionamento({ inicial }: { inicial: Horario[] }) {
    const [horarios, setHorarios] = useState(inicial);
    const [salvando, setSalvando] = useState(false);
    const erros = usePage().props.errors as Record<string, string>;
    const mudar = (indice: number, campo: 'abre' | 'fecha', valor: string) =>
        setHorarios((atuais) => atuais.map((horario, i) => (i === indice ? { ...horario, [campo]: valor } : horario)));
    return (
        <section aria-labelledby="horario" className="flex flex-col gap-3">
            <h2 id="horario" className="placa text-secao">
                Horário de funcionamento
            </h2>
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

/** Pausa de pedidos (H120): cozinha cheia, falta de entregador. */
function Pausa({ funcionamento, pausado }: Pick<Props, 'funcionamento' | 'pausado'>) {
    return (
        <section aria-labelledby="pausa" className="flex flex-col gap-3">
            <h2 id="pausa" className="placa text-secao">
                Pedidos agora
            </h2>
            <p role="status" className="font-semibold">
                {funcionamento.texto}.
            </p>
            {pausado ? (
                <Botao
                    variante="principal"
                    className="self-start"
                    onClick={() => router.delete('/cardapio-digital/pausa', opcoes)}
                >
                    Retomar pedidos
                </Botao>
            ) : (
                <div className="flex flex-wrap gap-3">
                    <Botao onClick={() => router.post('/cardapio-digital/pausa', { minutos: 30 }, opcoes)}>
                        Pausar 30 min
                    </Botao>
                    <Botao onClick={() => router.post('/cardapio-digital/pausa', { minutos: 60 }, opcoes)}>
                        Pausar 1 h
                    </Botao>
                    <Botao onClick={() => router.post('/cardapio-digital/pausa', {}, opcoes)}>
                        Pausar até eu voltar
                    </Botao>
                </div>
            )}
        </section>
    );
}

/** Publicação do cardápio digital (H64): link pelo identificador público da loja e QR para ele. */
/** Limites de pedido contra abuso (H147): a loja escolhe dentro da faixa. */
function LimitesDePedido({ limites }: { limites: NonNullable<Props['limites']> }) {
    return (
        <Form
            action="/cardapio-digital/limites"
            method="put"
            options={opcoes}
            transform={(dados) => ({ por_ip: Number(dados.por_ip), por_loja: Number(dados.por_loja) })}
            aria-label="Limite de pedidos"
            className="flex flex-col gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <h2 className="placa text-secao">Limite de pedidos</h2>
                    <p className="text-chapa-suave">
                        Segura robô e brincadeira sem atrapalhar o movimento. Passou do limite, o cliente espera um
                        minuto.
                    </p>
                    <Campo
                        rotulo="Pedidos por minuto do mesmo aparelho"
                        name="por_ip"
                        type="number"
                        defaultValue={limites.por_ip}
                        ajuda="De 5 a 30."
                        erro={errors.por_ip}
                    />
                    <Campo
                        rotulo="Pedidos por minuto na loja toda"
                        name="por_loja"
                        type="number"
                        defaultValue={limites.por_loja}
                        ajuda="De 10 a 120, somando todos os clientes."
                        erro={errors.por_loja}
                    />
                    <Botao type="submit" className="self-start" disabled={processing}>
                        Salvar limites
                    </Botao>
                </>
            )}
        </Form>
    );
}

export default function CardapioDigital({ publicado, link, horarios, funcionamento, pausado, limites }: Props) {
    const [enviando, setEnviando] = useState(false);
    const alternar = () =>
        router.put(
            '/cardapio-digital',
            { publicado: !publicado },
            {
                preserveScroll: true,
                onStart: () => setEnviando(true),
                onFinish: () => setEnviando(false),
            },
        );

    return (
        <>
            <Head title="Cardápio digital" />
            <CabecalhoPagina
                titulo="Cardápio digital"
                apoio="O cliente abre pelo link ou pelo QR Code, sem login, e vê só os produtos disponíveis."
            />
            <section className="flex max-w-xl flex-col gap-6">
                {publicado ? (
                    <>
                        <Aviso tom="sucesso">
                            <p>Cardápio no ar.</p>
                        </Aviso>
                        <p className="flex flex-col gap-1">
                            <span className="text-sm font-semibold">Link do cardápio</span>
                            <a
                                href={link}
                                target="_blank"
                                rel="noreferrer"
                                className="break-all underline"
                                translate="no"
                            >
                                {link}
                            </a>
                        </p>
                        <QrCode texto={link} rotulo="QR Code do cardápio digital" />
                        <Botao onClick={alternar} disabled={enviando}>
                            Tirar do ar
                        </Botao>
                    </>
                ) : (
                    <>
                        <p>O cardápio está fora do ar. Quem abrir o link vê "página não encontrada".</p>
                        <Botao variante="principal" onClick={alternar} disabled={enviando}>
                            Publicar cardápio
                        </Botao>
                    </>
                )}
                <Pausa funcionamento={funcionamento} pausado={pausado} />
                <HorarioDeFuncionamento key={JSON.stringify(horarios)} inicial={horarios} />
                {limites && <LimitesDePedido limites={limites} />}
            </section>
        </>
    );
}

CardapioDigital.layout = naRetaguarda;

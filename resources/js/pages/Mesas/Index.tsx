import { Form, Head, Link, router, usePage, usePoll } from '@inertiajs/react';
import { useState } from 'react';

import { QrCode } from '@/components/qr-code';

import { Aviso, Botao, CabecalhoPagina, Campo, Vazio, classesDeBotao } from '@/components/ui';
import { reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { tempoRealLigado, useMesas } from '@/tempo-real';

interface Mesa {
    id: number;
    nome: string;
    ocupada: boolean;
    aberto_centavos: number;
    codigo: string;
    /** Chamado aberto pelo QR (H122). */
    chamado: 'garcom' | 'conta' | null;
    /** Pedidos do QR do balcão para levar nesta mesa (D-128). */
    para_levar: { id: number; numero: string; pronto: boolean }[];
}

/** Pedido pago no balcão que o garçom leva até a mesa (D-128); não entra na comanda. */
function ParaLevar({ mesa }: { mesa: Mesa }) {
    if (mesa.para_levar.length === 0) return null;
    return (
        <ul aria-label={`Levar na mesa ${mesa.nome}`} className="flex flex-col gap-2">
            {mesa.para_levar.map((pedido) => (
                <li key={pedido.id} className="flex flex-col gap-1 rounded-ui border-[1.5px] border-azulejo p-2">
                    <span className="font-semibold">
                        Levar pedido {pedido.numero}
                        {pedido.pronto ? ': pronto' : ': em preparo'}
                    </span>
                    <Botao
                        variante={pedido.pronto ? 'principal' : undefined}
                        onClick={() => router.post(`/entregas-na-mesa/${pedido.id}`, {}, { preserveScroll: true })}
                    >
                        Entregue na mesa
                    </Botao>
                </li>
            ))}
        </ul>
    );
}

const SO_AS_MESAS = { only: ['mesas'] };

function OuvirMesas({ loja }: { loja: number }) {
    useMesas(loja, () => router.reload(SO_AS_MESAS));
    return null;
}

/** Selo escrito do chamado da mesa e "Atendido" para limpar (H122). */
function Chamado({ mesa }: { mesa: Mesa }) {
    if (!mesa.chamado) return null;
    return (
        <div className="flex flex-col gap-2">
            <p role="status" className="rounded-ui bg-ketchup px-2 py-1 font-bold text-sobre-ketchup">
                {mesa.chamado === 'conta' ? 'Pediu a conta' : 'Chamou o garçom'}
            </p>
            <Botao
                aria-label={`Atendido na mesa ${mesa.nome}`}
                onClick={() => router.delete(`/mesas/${mesa.id}/chamado`, { preserveScroll: true })}
            >
                Atendido
            </Botao>
        </div>
    );
}

interface Props {
    mesas: Mesa[];
    pode_cadastrar: boolean;
    /** Link do cardápio da loja; o QR da mesa leva a ele com o código da mesa. */
    cardapio: string;
    cardapio_publicado: boolean;
}

/** QR Codes das mesas para imprimir e colar: o cliente pede sentado e o pedido cai na comanda. */
function QrCodesDasMesas({ mesas, cardapio, publicado }: { mesas: Mesa[]; cardapio: string; publicado: boolean }) {
    const [aberto, setAberto] = useState(false);
    return (
        <section aria-labelledby="qr-das-mesas" className="mt-8 flex flex-col gap-3 print:mt-0">
            <h2 id="qr-das-mesas" className="placa text-secao print:hidden">
                QR Code das mesas
            </h2>
            <p className="max-w-prose text-apoio text-chapa-suave print:hidden">
                Cole um em cada mesa. O cliente lê com a câmera, pede pelo cardápio e o pedido entra na comanda da mesa,
                direto na cozinha. O QR só aceita pedido com a mesa aberta aqui; depois da conta fechada, para de
                aceitar. A conta é paga no fechamento da mesa.
            </p>
            {!publicado && (
                <Aviso tom="atencao">
                    <p>
                        O cardápio digital está fora do ar. <Link href="/cardapio-digital">Publique o cardápio</Link>{' '}
                        para os QR Codes funcionarem.
                    </p>
                </Aviso>
            )}
            <div className="flex flex-wrap gap-3 print:hidden">
                <Botao onClick={() => setAberto((atual) => !atual)} aria-expanded={aberto}>
                    {aberto ? 'Esconder QR Codes' : 'Ver QR Codes'}
                </Botao>
                {aberto && <Botao onClick={() => window.print()}>Imprimir</Botao>}
            </div>
            {aberto && (
                <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 print:grid-cols-3">
                    {mesas.map((mesa) => (
                        <li
                            key={mesa.id}
                            className="flex break-inside-avoid flex-col items-center gap-2 rounded-ui border-[1.5px] border-linha bg-papel p-4"
                        >
                            <span className="placa text-secao">Mesa {mesa.nome}</span>
                            <QrCode texto={`${cardapio}?mesa=${mesa.codigo}`} rotulo={`QR Code da mesa ${mesa.nome}`} />
                            <span className="text-center text-apoio">Aponte a câmera e faça seu pedido</span>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

/** Mapa de mesas (H70): livre ou ocupada escrito, não só pela cor (docs/design.md). */
export default function Mesas({ mesas, pode_cadastrar, cardapio, cardapio_publicado }: Props) {
    const { props } = usePage();
    const erro = (props.errors as Record<string, string>).mesa;
    // ponytail: sem tempo real, o chamado aparece em até 15 s.
    usePoll(15_000, SO_AS_MESAS);
    return (
        <>
            <Head title="Mesas" />
            {tempoRealLigado() && props.auth.loja && <OuvirMesas loja={props.auth.loja.id} />}
            <CabecalhoPagina titulo="Mesas" apoio="Abra a mesa para o garçom lançar os pedidos pelo celular." />
            {erro && (
                <Aviso tom="erro">
                    <p>{erro}</p>
                </Aviso>
            )}
            {mesas.length === 0 ? (
                <Vazio titulo="Nenhuma mesa cadastrada.">
                    Cadastre as mesas no campo "Nova mesa", abaixo. O garçom entra com o próprio usuário pelo celular e
                    abre esta tela.
                </Vazio>
            ) : (
                <ul aria-label="Mapa de mesas" className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                    {mesas.map((mesa) => (
                        <li
                            key={mesa.id}
                            className={`flex flex-col gap-2 rounded-ui border-[1.5px] p-4 ${mesa.ocupada ? 'border-mostarda bg-balcao' : 'border-linha bg-papel'}`}
                        >
                            <span className="placa text-secao">{mesa.nome}</span>
                            <span className="font-semibold">{mesa.ocupada ? 'Ocupada' : 'Livre'}</span>
                            <Chamado mesa={mesa} />
                            <ParaLevar mesa={mesa} />
                            {mesa.ocupada ? (
                                <>
                                    <span className="numeros text-chapa-suave">{reais(mesa.aberto_centavos)}</span>
                                    <Link href={`/mesas/${mesa.id}`} className={classesDeBotao('principal')}>
                                        Ver mesa {mesa.nome}
                                    </Link>
                                </>
                            ) : (
                                <Botao
                                    onClick={() =>
                                        router.post(`/mesas/${mesa.id}/abertura`, {}, { preserveScroll: true })
                                    }
                                >
                                    Abrir mesa {mesa.nome}
                                </Botao>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            {pode_cadastrar && mesas.length > 0 && (
                <QrCodesDasMesas mesas={mesas} cardapio={cardapio} publicado={cardapio_publicado} />
            )}
            {pode_cadastrar && (
                <Form
                    action="/mesas"
                    method="post"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    className="mt-8 flex max-w-sm flex-col gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <Campo
                                rotulo="Nova mesa"
                                name="nome"
                                ajuda="Número ou nome, como 12 ou Varanda 3."
                                erro={errors.nome}
                            />
                            <Botao type="submit" className="self-start" disabled={processing}>
                                Cadastrar mesa
                            </Botao>
                        </>
                    )}
                </Form>
            )}
        </>
    );
}

Mesas.layout = naRetaguarda;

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
    /** Porcentagem da taxa de serviço; só para quem configura a loja (H125). */
    taxa_de_servico: number | null;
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

/** Taxa de serviço da mesa (H125): o dono liga e escolhe a porcentagem; zero desliga. */
function TaxaDeServico({ percentual }: { percentual: number }) {
    return (
        <Form
            action="/mesas/taxa-de-servico"
            method="put"
            options={{ preserveScroll: true }}
            transform={(dados) => ({ percentual: Number(String(dados.percentual).replace(',', '.')) || 0 })}
            aria-label="Taxa de serviço"
            className="mt-8 flex flex-wrap items-end gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <Campo
                        rotulo="Taxa de serviço (%)"
                        name="percentual"
                        inputMode="decimal"
                        defaultValue={String(percentual).replace('.', ',')}
                        ajuda="Zero desliga. Opcional para o cliente: o garçom tira da conta se ele não aceitar. Acima de 10% pode ser tributada."
                        erro={errors.percentual}
                    />
                    <Botao type="submit" disabled={processing}>
                        Salvar taxa
                    </Botao>
                </>
            )}
        </Form>
    );
}

/** Mapa de mesas (H70): livre ou ocupada escrito, não só pela cor (docs/design.md). */
export default function Mesas({ mesas, pode_cadastrar, cardapio, cardapio_publicado, taxa_de_servico }: Props) {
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
                <Vazio titulo="Nenhuma mesa cadastrada." />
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
            {taxa_de_servico !== null && <TaxaDeServico percentual={taxa_de_servico} />}
            {pode_cadastrar && (
                <Form
                    action="/mesas"
                    method="post"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    className="mt-8 flex flex-wrap items-end gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <Campo
                                rotulo="Nova mesa"
                                name="nome"
                                ajuda="Número ou nome, como 12 ou Varanda 3."
                                erro={errors.nome}
                            />
                            <Botao type="submit" disabled={processing}>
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

import { Form, Head, Link, router, usePage } from '@inertiajs/react';

import { Aviso, Botao, CabecalhoPagina, Campo, Vazio, classesDeBotao } from '@/components/ui';
import { reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Mesa {
    id: number;
    nome: string;
    ocupada: boolean;
    aberto_centavos: number;
}

/** Mapa de mesas (H70): livre ou ocupada escrito, não só pela cor (docs/design.md). */
export default function Mesas({ mesas, pode_cadastrar }: { mesas: Mesa[]; pode_cadastrar: boolean }) {
    const erro = (usePage().props.errors as Record<string, string>).mesa;
    return (
        <>
            <Head title="Mesas" />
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

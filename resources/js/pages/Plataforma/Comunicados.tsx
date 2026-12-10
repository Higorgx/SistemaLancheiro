import { Form, Head, router } from '@inertiajs/react';

import { CAMPO_ESCOLHA } from '@/components/plataforma';
import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Selo, Vazio } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';

interface Comunicado {
    id: number;
    texto: string;
    plano: string | null;
    inicio: string;
    fim: string;
    situacao: 'no_ar' | 'agendado' | 'encerrado';
}

const SITUACOES = {
    no_ar: { estado: 'feita', rotulo: 'No ar' },
    agendado: { estado: 'andamento', rotulo: 'Agendado' },
    encerrado: { estado: 'pendente', rotulo: 'Encerrado' },
} as const;

/** Comunicados para as lojas (H158): todas ou por plano, com início e fim, em faixa na retaguarda. */
export default function Comunicados({
    comunicados,
    planos,
}: {
    comunicados: Comunicado[];
    planos: { id: number; nome: string }[];
}) {
    return (
        <>
            <Head title="Comunicados" />
            <CabecalhoPagina titulo="Comunicados" apoio="Aparecem como faixa no topo da retaguarda das lojas." />

            <Form
                action="/plataforma/comunicados"
                method="post"
                resetOnSuccess
                transform={(dados) => ({ ...dados, plano_id: dados.plano_id ? Number(dados.plano_id) : null })}
                className="flex max-w-2xl flex-col gap-4 rounded-ui bg-papel p-4"
            >
                {({ errors, processing }) => (
                    <>
                        <FocoNoPrimeiroErro erros={errors} />
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Aviso</span>
                            <textarea
                                name="texto"
                                required
                                maxLength={300}
                                rows={3}
                                className={CAMPO_ESCOLHA}
                                aria-invalid={errors.texto ? true : undefined}
                            />
                            {errors.texto && <span className="text-apoio text-ketchup">{errors.texto}</span>}
                        </label>
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Para</span>
                            <select name="plano_id" className={CAMPO_ESCOLHA} defaultValue="">
                                <option value="">Todas as lojas</option>
                                {planos.map((plano) => (
                                    <option key={plano.id} value={plano.id}>
                                        Lojas do plano {plano.nome}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Campo rotulo="Início" name="inicio" type="datetime-local" required erro={errors.inicio} />
                            <Campo rotulo="Fim" name="fim" type="datetime-local" required erro={errors.fim} />
                        </div>
                        <Botao type="submit" disabled={processing} className="self-start">
                            Publicar comunicado
                        </Botao>
                    </>
                )}
            </Form>

            {comunicados.length === 0 ? (
                <Vazio titulo="Nenhum comunicado publicado." />
            ) : (
                <ul className="flex max-w-3xl flex-col divide-y divide-linha">
                    {comunicados.map((comunicado) => (
                        <li key={comunicado.id} className="flex flex-wrap items-start gap-3 py-3">
                            <div className="flex min-w-0 flex-1 flex-col gap-1">
                                <p>{comunicado.texto}</p>
                                <p className="text-apoio text-chapa-suave">
                                    {comunicado.plano ? `Plano ${comunicado.plano}` : 'Todas as lojas'}, de{' '}
                                    <span className="numeros">{comunicado.inicio}</span> a{' '}
                                    <span className="numeros">{comunicado.fim}</span>
                                </p>
                            </div>
                            <Selo estado={SITUACOES[comunicado.situacao].estado}>
                                {SITUACOES[comunicado.situacao].rotulo}
                            </Selo>
                            {comunicado.situacao !== 'encerrado' && (
                                <Botao
                                    variante="secundario"
                                    onClick={() =>
                                        router.delete(`/plataforma/comunicados/${comunicado.id}`, {
                                            preserveScroll: true,
                                        })
                                    }
                                >
                                    Tirar do ar
                                </Botao>
                            )}
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Comunicados.layout = naPlataforma;

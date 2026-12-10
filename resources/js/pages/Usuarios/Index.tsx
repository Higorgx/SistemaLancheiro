import { Form, Head, useForm } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Selo, Vazio } from '@/components/ui';
import { data, hora } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Pessoa {
    vinculo_id: number;
    perfil_id: number;
    editavel: boolean;
    nome: string;
    email: string;
    perfil: string;
    ativo: boolean;
}

interface Convite {
    id: number;
    email: string;
    perfil: string;
    expira_em: string;
    reenvio_em: string;
}

interface Perfil {
    id: number;
    nome: string;
}

function LinhaDaPessoa({ pessoa, perfis }: { pessoa: Pessoa; perfis: Perfil[] }) {
    const formulario = useForm({ perfil_id: pessoa.perfil_id, ativo: pessoa.ativo });
    const salvar = () => formulario.put(`/usuarios/${pessoa.vinculo_id}`, { preserveScroll: true });

    return (
        <li className="flex min-h-14 flex-wrap items-center gap-x-4 gap-y-2 border-b border-linha px-4 py-2 last:border-b-0">
            <span className="min-w-0 flex-1">
                <span className="block truncate font-semibold">{pessoa.nome}</span>
                <span className="block truncate text-apoio text-chapa-suave">{pessoa.email}</span>
            </span>
            {pessoa.editavel ? (
                <>
                    <label className="flex items-center gap-2">
                        <span className="sr-only">Perfil de {pessoa.nome}</span>
                        <select
                            value={formulario.data.perfil_id}
                            onChange={(evento) => formulario.setData('perfil_id', Number(evento.target.value))}
                            className="min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                        >
                            {!perfis.some((perfil) => perfil.id === pessoa.perfil_id) && (
                                <option value={pessoa.perfil_id}>{pessoa.perfil}</option>
                            )}
                            {perfis.map((perfil) => (
                                <option key={perfil.id} value={perfil.id}>
                                    {perfil.nome}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex min-h-11 cursor-pointer items-center gap-2">
                        <input
                            type="checkbox"
                            checked={formulario.data.ativo}
                            onChange={(evento) => formulario.setData('ativo', evento.target.checked)}
                            className="size-5 accent-(--color-chapa)"
                        />
                        Ativo
                    </label>
                    <Botao onClick={salvar} disabled={!formulario.isDirty || formulario.processing}>
                        {formulario.processing ? 'Salvando…' : 'Salvar'}
                    </Botao>
                    {formulario.errors.perfil_id && (
                        <p role="alert" className="w-full text-apoio text-ketchup">
                            {formulario.errors.perfil_id}
                        </p>
                    )}
                </>
            ) : (
                <>
                    <span>{pessoa.perfil}</span>
                    {!pessoa.ativo && <Selo estado="bloqueada">Desativado</Selo>}
                </>
            )}
        </li>
    );
}

function LinhaDoConvite({ convite }: { convite: Convite }) {
    const formulario = useForm({});
    const liberaEm = new Date(convite.reenvio_em).getTime();
    const [travado, setTravado] = useState(() => Date.now() < liberaEm);
    useEffect(() => {
        const falta = liberaEm - Date.now();
        setTravado(falta > 0);
        if (falta <= 0) return;
        const espera = setTimeout(() => setTravado(false), falta);
        return () => clearTimeout(espera);
    }, [liberaEm]);
    const erro = (formulario.errors as Record<string, string>).convite;
    const reenviar = () => formulario.post(`/convites/${convite.id}/reenvio`, { preserveScroll: true });

    return (
        <li className="flex min-h-12 flex-wrap items-center gap-x-4 gap-y-2 border-b border-linha px-4 py-2 last:border-b-0">
            <span className="min-w-0 flex-1 truncate">{convite.email}</span>
            <span>{convite.perfil}</span>
            <span className="text-apoio text-chapa-suave">vale até {data(new Date(convite.expira_em))}</span>
            <Botao onClick={reenviar} disabled={travado || formulario.processing}>
                {formulario.processing
                    ? 'Reenviando…'
                    : travado
                      ? `Reenviar às ${hora(convite.reenvio_em)}`
                      : 'Reenviar e-mail'}
            </Botao>
            {erro && (
                <p role="alert" className="w-full text-apoio text-ketchup">
                    {erro}
                </p>
            )}
        </li>
    );
}

export default function Usuarios({
    pessoas,
    convites,
    perfis,
}: {
    pessoas: Pessoa[];
    convites: Convite[];
    perfis: Perfil[];
}) {
    return (
        <>
            <Head title="Pessoas" />
            <CabecalhoPagina titulo="Pessoas" />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="pessoas-da-loja" className="flex flex-col gap-3">
                    <h2 id="pessoas-da-loja" className="placa text-secao">
                        Quem usa a loja
                    </h2>
                    <ul className="flex flex-col bg-papel">
                        {pessoas.map((pessoa) => (
                            <LinhaDaPessoa
                                key={`${pessoa.vinculo_id}-${pessoa.perfil_id}-${pessoa.ativo}`}
                                pessoa={pessoa}
                                perfis={perfis}
                            />
                        ))}
                    </ul>
                    <h2 className="placa text-secao">Convites aguardando</h2>
                    {convites.length === 0 ? (
                        <Vazio titulo="Nenhum convite aguardando.">
                            Os convites enviados aparecem aqui até serem aceitos.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {convites.map((convite) => (
                                <LinhaDoConvite key={`${convite.id}-${convite.reenvio_em}`} convite={convite} />
                            ))}
                        </ul>
                    )}
                </section>
                <section aria-labelledby="convidar" className="flex flex-col gap-3">
                    <h2 id="convidar" className="placa text-secao">
                        Convidar pessoa
                    </h2>
                    <Form action="/convites" method="post" resetOnSuccess className="flex flex-col gap-4 bg-papel p-5">
                        {({ errors, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={errors} />
                                <Campo
                                    rotulo="E-mail"
                                    name="email"
                                    type="email"
                                    autoComplete="off"
                                    spellCheck={false}
                                    maxLength={255}
                                    required
                                    erro={errors.email}
                                />
                                <label className="flex flex-col gap-1">
                                    <span className="font-semibold">Perfil</span>
                                    <select
                                        name="perfil_id"
                                        required
                                        defaultValue=""
                                        aria-invalid={errors.perfil_id ? true : undefined}
                                        className="min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa transition-[border-color] duration-(--duracao-toque) ease-toque hover:border-chapa focus-visible:border-azulejo"
                                    >
                                        {/* Sem perfil pré-escolhido: o primeiro da lista é Proprietário, acesso total. */}
                                        <option value="" disabled>
                                            Escolha o perfil
                                        </option>
                                        {perfis.map((perfil) => (
                                            <option key={perfil.id} value={perfil.id}>
                                                {perfil.nome}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.perfil_id && (
                                        <span className="text-apoio text-ketchup">{errors.perfil_id}</span>
                                    )}
                                </label>
                                <p className="text-apoio text-chapa-suave">
                                    A pessoa recebe um link por e-mail. Ele vale por 7 dias e só pode ser usado uma vez.
                                </p>
                                <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                                    {processing ? 'Enviando…' : 'Enviar convite'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </>
    );
}

Usuarios.layout = naRetaguarda;

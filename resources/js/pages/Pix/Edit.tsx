import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

// Os mesmos tipos de `validar_chave` em src/pix.rs.
const TIPOS = {
    cpf: 'CPF',
    cnpj: 'CNPJ',
    email: 'E-mail',
    telefone: 'Telefone',
    aleatoria: 'Chave aleatória',
} as const;

type Tipo = keyof typeof TIPOS;
type Modo = 'chave' | 'automatico';

interface Pix {
    modo: Modo;
    tipo: Tipo | null;
    chave: string | null;
    recebedor: string | null;
    cidade: string | null;
}

interface Props {
    pix: Pix | null;
    pode_alterar: boolean;
}

const MODOS: [Modo, string, string][] = [
    [
        'chave',
        'Pix pela chave',
        'O caixa mostra o QR Code com a chave da loja e confirma o recebimento olhando o extrato.',
    ],
    [
        'automatico',
        'Pix com confirmação automática',
        'A venda baixa sozinha pelo retorno do provedor. Ainda não disponível: a conexão com o provedor vem depois.',
    ],
];

function Resumo({ pix }: { pix: Pix | null }) {
    if (!pix) return <p className="text-chapa-suave">A loja ainda não cadastrou o Pix.</p>;
    if (pix.modo === 'automatico') return <p>Pix com confirmação automática.</p>;
    return (
        <dl className="grid max-w-xl grid-cols-[auto_1fr] gap-x-4 gap-y-2">
            <dt className="font-semibold">Tipo</dt>
            <dd>{pix.tipo ? TIPOS[pix.tipo] : '-'}</dd>
            <dt className="font-semibold">Chave</dt>
            <dd className="numeros">{pix.chave}</dd>
            <dt className="font-semibold">Recebedor</dt>
            <dd>{pix.recebedor}</dd>
            <dt className="font-semibold">Cidade</dt>
            <dd>{pix.cidade}</dd>
        </dl>
    );
}

export default function PixDaLoja({ pix, pode_alterar }: Props) {
    const formulario = useForm({
        modo: pix?.modo ?? 'chave',
        tipo: pix?.tipo ?? 'cpf',
        chave: pix?.chave ?? '',
        recebedor: pix?.recebedor ?? '',
        cidade: pix?.cidade ?? '',
        senha: '',
    });

    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put('/pix', {
            preserveScroll: true,
            onFinish: () => formulario.reset('senha'),
        });
    };

    if (!pode_alterar) {
        return (
            <>
                <Head title="Pix" />
                <CabecalhoPagina titulo="Pix da loja" />
                <Resumo pix={pix} />
                <p className="text-chapa-suave">Só o proprietário vê a chave inteira e pode alterar.</p>
            </>
        );
    }

    const pelaChave = formulario.data.modo === 'chave';

    return (
        <>
            <Head title="Pix" />
            <CabecalhoPagina titulo="Pix da loja" />
            <form onSubmit={salvar} className="flex max-w-xl flex-col gap-5">
                <FocoNoPrimeiroErro erros={formulario.errors} />
                <fieldset className="flex flex-col gap-2">
                    <legend className="mb-2 font-semibold">Como a loja recebe Pix</legend>
                    {MODOS.map(([valor, nome, ajuda]) => (
                        <label
                            key={valor}
                            className="flex cursor-pointer items-start gap-3 rounded-ui border-[1.5px] border-chapa-suave p-3 has-checked:border-chapa"
                        >
                            <input
                                type="radio"
                                name="modo"
                                checked={formulario.data.modo === valor}
                                onChange={() => formulario.setData('modo', valor)}
                                className="mt-1 size-5 accent-(--color-chapa)"
                            />
                            <span className="flex flex-col">
                                <span className="font-semibold">{nome}</span>
                                <span className="text-apoio text-chapa-suave">{ajuda}</span>
                            </span>
                        </label>
                    ))}
                    {formulario.errors.modo && (
                        <p role="alert" className="text-apoio text-ketchup">
                            {formulario.errors.modo}
                        </p>
                    )}
                </fieldset>

                {pelaChave && (
                    <>
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Tipo da chave</span>
                            <select
                                name="tipo"
                                value={formulario.data.tipo}
                                onChange={(evento) => formulario.setData('tipo', evento.target.value as Tipo)}
                                aria-invalid={formulario.errors.tipo ? true : undefined}
                                className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                            >
                                {(Object.keys(TIPOS) as Tipo[]).map((tipo) => (
                                    <option key={tipo} value={tipo}>
                                        {TIPOS[tipo]}
                                    </option>
                                ))}
                            </select>
                            {formulario.errors.tipo && (
                                <span role="alert" className="text-apoio text-ketchup">
                                    {formulario.errors.tipo}
                                </span>
                            )}
                        </label>
                        <Campo
                            rotulo="Chave Pix"
                            name="chave"
                            autoComplete="off"
                            spellCheck={false}
                            maxLength={77}
                            mascara={['cpf', 'cnpj'].includes(formulario.data.tipo) ? 'documento' : undefined}
                            ajuda={formulario.data.tipo === 'telefone' ? 'Com +55 e o DDD.' : undefined}
                            value={formulario.data.chave}
                            onChange={(evento) => formulario.setData('chave', evento.target.value)}
                            erro={formulario.errors.chave}
                        />
                        <Campo
                            rotulo="Nome do recebedor"
                            name="recebedor"
                            ajuda="Como aparece no app do banco do cliente. Até 25 caracteres."
                            maxLength={25}
                            value={formulario.data.recebedor}
                            onChange={(evento) => formulario.setData('recebedor', evento.target.value)}
                            erro={formulario.errors.recebedor}
                        />
                        <Campo
                            rotulo="Cidade"
                            name="cidade"
                            maxLength={15}
                            autoComplete="address-level2"
                            value={formulario.data.cidade}
                            onChange={(evento) => formulario.setData('cidade', evento.target.value)}
                            erro={formulario.errors.cidade}
                        />
                    </>
                )}

                <Aviso tom="informacao">
                    <p>Todos os proprietários recebem um e-mail avisando da alteração.</p>
                </Aviso>
                <Campo
                    rotulo="Sua senha"
                    name="senha"
                    type="password"
                    autoComplete="current-password"
                    ajuda="Para alterar o Pix, digite sua senha de novo."
                    required
                    value={formulario.data.senha}
                    onChange={(evento) => formulario.setData('senha', evento.target.value)}
                    erro={formulario.errors.senha}
                />
                <Botao type="submit" variante="principal" className="self-start" disabled={formulario.processing}>
                    {formulario.processing ? 'Salvando…' : 'Salvar Pix'}
                </Botao>
            </form>
        </>
    );
}

PixDaLoja.layout = naRetaguarda;

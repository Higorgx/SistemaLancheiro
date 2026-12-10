import { Form, Head } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Selo } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';

interface Membro {
    usuario_id: number;
    nome: string;
    email: string;
    papel: 'dono' | 'financeiro' | 'suporte';
    ativo: boolean;
    segundo_fator: boolean;
    desde: string;
}

const PAPEIS = [
    { valor: 'dono', nome: 'Dono da plataforma', explica: 'Tudo, inclusive equipe, planos e auditoria.' },
    { valor: 'financeiro', nome: 'Financeiro', explica: 'Assinaturas, cobranças, teste grátis e reativação.' },
    { valor: 'suporte', nome: 'Suporte', explica: 'Lojas, uso e sessão de suporte só leitura.' },
] as const;

const CAMPO_ESCOLHA = 'min-h-11 rounded-ui border-[1.5px] border-linha bg-papel px-3 focus-visible:border-chapa';

function EscolhaDoPapel({ inicial, rotulo }: { inicial?: string; rotulo: string }) {
    return (
        <label className="flex flex-col gap-1">
            <span className="font-semibold">{rotulo}</span>
            <select name="papel" defaultValue={inicial ?? 'suporte'} className={CAMPO_ESCOLHA}>
                {PAPEIS.map((papel) => (
                    <option key={papel.valor} value={papel.valor}>
                        {papel.nome}
                    </option>
                ))}
            </select>
        </label>
    );
}

function AlterarAcesso({ membro }: { membro: Membro }) {
    return (
        <Form
            action={`/plataforma/equipe/${membro.usuario_id}`}
            method="put"
            options={{ preserveScroll: true }}
            className="flex flex-wrap items-end gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <EscolhaDoPapel inicial={membro.papel} rotulo={`Papel de ${membro.nome}`} />
                    <label className="flex min-h-11 items-center gap-2">
                        <input type="hidden" name="ativo" value="false" />
                        <input
                            type="checkbox"
                            name="ativo"
                            value="true"
                            defaultChecked={membro.ativo}
                            className="size-5 accent-chapa"
                        />
                        Com acesso
                    </label>
                    <Campo
                        rotulo="Motivo"
                        name="motivo"
                        required
                        maxLength={300}
                        className="min-w-56 flex-1"
                        erro={errors.motivo ?? errors.papel}
                    />
                    <Botao type="submit" disabled={processing}>
                        Salvar acesso
                    </Botao>
                </>
            )}
        </Form>
    );
}

export default function Equipe({ equipe, eu }: { equipe: Membro[]; eu: number }) {
    return (
        <>
            <Head title="Equipe da plataforma" />
            <CabecalhoPagina
                titulo="Equipe"
                apoio="Quem administra a plataforma. Todos precisam do segundo fator para abrir o painel."
            />

            <ul className="flex max-w-4xl flex-col">
                {equipe.map((membro) => (
                    <li key={membro.usuario_id} className="flex flex-col gap-3 border-b border-linha py-4">
                        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                            <span className="font-bold">{membro.nome}</span>
                            <span className="text-chapa-suave">{membro.email}</span>
                            <Selo estado={membro.ativo ? 'feita' : 'pendente'}>
                                {membro.ativo
                                    ? PAPEIS.find((papel) => papel.valor === membro.papel)?.nome
                                    : 'Sem acesso'}
                            </Selo>
                            {!membro.segundo_fator && membro.ativo && <Selo estado="adiada">Sem segundo fator</Selo>}
                            <span className="text-apoio text-chapa-suave">Desde {membro.desde}</span>
                        </div>
                        {membro.usuario_id === eu ? (
                            <p className="text-apoio text-chapa-suave">
                                Este é você. Outra pessoa dona da plataforma muda o seu acesso.
                            </p>
                        ) : (
                            <AlterarAcesso membro={membro} />
                        )}
                    </li>
                ))}
            </ul>

            <section aria-labelledby="incluir" className="flex max-w-xl flex-col gap-4">
                <h2 id="incluir" className="placa text-secao">
                    Incluir pessoa
                </h2>
                <p className="text-chapa-suave">
                    A pessoa precisa ter conta no Lancheiro. No primeiro acesso ao painel, ela liga o segundo fator.
                </p>
                <Form
                    action="/plataforma/equipe"
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-4 bg-papel p-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <FocoNoPrimeiroErro erros={errors} />
                            <Campo rotulo="E-mail da conta" name="email" type="email" required erro={errors.email} />
                            <EscolhaDoPapel rotulo="Papel" />
                            <ul className="flex flex-col gap-1 text-apoio text-chapa-suave">
                                {PAPEIS.map((papel) => (
                                    <li key={papel.valor}>
                                        <strong>{papel.nome}:</strong> {papel.explica}
                                    </li>
                                ))}
                            </ul>
                            <Campo rotulo="Motivo" name="motivo" required maxLength={300} erro={errors.motivo} />
                            <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                                Incluir na equipe
                            </Botao>
                        </>
                    )}
                </Form>
            </section>
        </>
    );
}

Equipe.layout = naPlataforma;

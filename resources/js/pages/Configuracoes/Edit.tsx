import { Head, router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Botao, CabecalhoPagina, Campo } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { MODELOS } from '@/pages/Cadastro/Create';

// Os mesmos campos de `Modulos` em src/models/configuracao.rs.
const MODULOS = {
    mesa: 'Mesas',
    delivery: 'Entrega',
    link: 'Pedido por link',
    cardapio: 'Cardápio digital',
    whatsapp: 'WhatsApp',
    pix: 'Pix',
    impressao: 'Impressão',
    fiscal: 'Nota fiscal',
    cozinha_por_estacao: 'Cozinha por estação',
    perfis_personalizados: 'Perfis personalizados',
} as const;

type Modulos = Record<keyof typeof MODULOS, boolean>;

interface Props {
    nome: string;
    telefone: string | null;
    modelo: string;
    modulos: Modulos;
}

export default function Configuracoes({ nome, telefone, modelo, modulos }: Props) {
    const formulario = useForm({ nome, telefone: telefone ?? '', modulos });
    const [novoModelo, setNovoModelo] = useState(modelo);
    const [confirmando, setConfirmando] = useState(false);
    const nomeDoModelo = (valor: string) => MODELOS.find((item) => item.valor === valor)?.nome ?? valor;

    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put('/configuracoes', { preserveScroll: true });
    };

    const aplicar = () => {
        setConfirmando(false);
        router.post(
            '/configuracoes/modelo',
            { modelo: novoModelo },
            {
                preserveScroll: true,
                // O formulário guarda os módulos de antes; o modelo acabou de trocá-los.
                onSuccess: (pagina) => formulario.setData('modulos', (pagina.props as unknown as Props).modulos),
            },
        );
    };

    return (
        <>
            <Head title="Configurações" />
            <CabecalhoPagina titulo="Configurações" />
            <form onSubmit={salvar} className="flex max-w-xl flex-col gap-5">
                <Campo
                    rotulo="Nome da loja"
                    name="nome"
                    required
                    value={formulario.data.nome}
                    onChange={(evento) => formulario.setData('nome', evento.target.value)}
                    erro={formulario.errors.nome}
                />
                <Campo
                    rotulo="Telefone"
                    name="telefone"
                    type="tel"
                    autoComplete="tel"
                    maxLength={20}
                    value={formulario.data.telefone}
                    onChange={(evento) => formulario.setData('telefone', evento.target.value)}
                    erro={formulario.errors.telefone}
                />
                <fieldset className="flex flex-col gap-2">
                    <legend className="mb-2 font-semibold">Módulos ligados</legend>
                    <div className="grid gap-2 sm:grid-cols-2">
                        {(Object.keys(MODULOS) as (keyof Modulos)[]).map((chave) => (
                            <label key={chave} className="flex min-h-12 cursor-pointer items-center gap-3">
                                <input
                                    type="checkbox"
                                    name={`modulos.${chave}`}
                                    checked={formulario.data.modulos[chave]}
                                    onChange={(evento) =>
                                        formulario.setData('modulos', {
                                            ...formulario.data.modulos,
                                            [chave]: evento.target.checked,
                                        })
                                    }
                                    className="size-5 accent-(--color-chapa)"
                                />
                                {MODULOS[chave]}
                            </label>
                        ))}
                    </div>
                </fieldset>
                <Botao type="submit" variante="principal" className="self-start" disabled={formulario.processing}>
                    {formulario.processing ? 'Salvando…' : 'Salvar configurações'}
                </Botao>
            </form>

            <section aria-labelledby="modelo-da-loja" className="flex max-w-xl flex-col gap-3">
                <h2 id="modelo-da-loja" className="text-produto font-bold">
                    Modelo da loja
                </h2>
                <p className="text-chapa-suave">
                    Agora: {nomeDoModelo(modelo)}. Aplicar um modelo volta os módulos ao padrão dele. Perfis, pessoas e
                    vendas não mudam.
                </p>
                <label className="flex flex-col gap-1">
                    <span className="font-semibold">Modelo</span>
                    <select
                        name="modelo"
                        value={novoModelo}
                        onChange={(evento) => setNovoModelo(evento.target.value)}
                        className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3"
                    >
                        {MODELOS.map((item) => (
                            <option key={item.valor} value={item.valor}>
                                {item.nome}
                            </option>
                        ))}
                    </select>
                </label>
                <Botao type="button" className="self-start" onClick={() => setConfirmando(true)}>
                    Aplicar modelo
                </Botao>
                <Confirmacao
                    aberta={confirmando}
                    aoMudar={setConfirmando}
                    titulo={`Aplicar o modelo ${nomeDoModelo(novoModelo)}?`}
                    confirmar="Aplicar modelo"
                    cancelar="Manter como está"
                    aoConfirmar={aplicar}
                >
                    Os módulos voltam ao padrão desse modelo. O que você ligou ou desligou à mão se perde.
                </Confirmacao>
            </section>
        </>
    );
}

Configuracoes.layout = naRetaguarda;

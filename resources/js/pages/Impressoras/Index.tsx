import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Impressora {
    id: number;
    nome: string;
    conexao: 'usb' | 'rede';
    endereco: string;
    largura_mm: 58 | 80;
}

type NomeDoPonto = 'caixa' | 'balcao' | 'cozinha';

interface Props {
    impressoras: Impressora[];
    pontos: { ponto: NomeDoPonto; impressora_id: number }[];
    documentos_ativos: string[];
}

const PONTOS: [NomeDoPonto, string, string][] = [
    ['caixa', 'Caixa', 'Cupom fiscal, pagamento, fechamento, sangria, suprimento e Pix.'],
    ['balcao', 'Balcão', 'Ficha, retirada e pré-conta.'],
    ['cozinha', 'Cozinha', 'Comanda dos pedidos.'],
];

const DOCUMENTOS: [string, [string, string][]][] = [
    [
        'Caixa',
        [
            ['cupom_fiscal', 'Cupom fiscal'],
            ['pagamento', 'Comprovante de pagamento'],
            ['fechamento', 'Fechamento do caixa'],
            ['sangria', 'Sangria'],
            ['suprimento', 'Suprimento'],
        ],
    ],
    [
        'Balcão',
        [
            ['ficha', 'Ficha'],
            ['retirada', 'Retirada'],
            ['pre_conta', 'Pré-conta'],
        ],
    ],
];

const classeDoSelect =
    'min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo';

/** Cadastro e edição de uma impressora (H41 CA1). */
function FormularioDaImpressora({ impressora, aoTerminar }: { impressora?: Impressora; aoTerminar?: () => void }) {
    const formulario = useForm({
        nome: impressora?.nome ?? '',
        conexao: impressora?.conexao ?? 'usb',
        endereco: impressora?.endereco ?? '',
        largura_mm: String(impressora?.largura_mm ?? 80),
    });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({ ...dados, largura_mm: Number(dados.largura_mm) }));
        const opcoes = {
            preserveScroll: true,
            onSuccess: () => {
                if (!impressora) formulario.reset();
                aoTerminar?.();
            },
        };
        if (impressora) formulario.put(`/impressoras/${impressora.id}`, opcoes);
        else formulario.post('/impressoras', opcoes);
    };
    const rotulo = impressora ? `Editar ${impressora.nome}` : 'Nova impressora';

    return (
        <form onSubmit={salvar} aria-label={rotulo} className="flex flex-col gap-4">
            <FocoNoPrimeiroErro erros={formulario.errors} />
            <Campo
                rotulo="Nome"
                value={formulario.data.nome}
                onChange={(evento) => formulario.setData('nome', evento.target.value)}
                maxLength={60}
                autoComplete="off"
                placeholder="Ex.: Térmica do caixa"
                required
                erro={formulario.errors.nome}
            />
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 font-semibold">Conexão</legend>
                <div className="flex gap-2">
                    {(
                        [
                            ['usb', 'USB'],
                            ['rede', 'Rede'],
                        ] as const
                    ).map(([valor, nome]) => (
                        <label
                            key={valor}
                            className="flex min-h-11 flex-1 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-chapa-suave px-3 has-checked:border-chapa"
                        >
                            <input
                                type="radio"
                                name={`conexao-${impressora?.id ?? 'nova'}`}
                                checked={formulario.data.conexao === valor}
                                onChange={() => formulario.setData('conexao', valor)}
                                className="size-5 accent-(--color-chapa)"
                            />
                            {nome}
                        </label>
                    ))}
                </div>
                {formulario.errors.conexao && (
                    <p role="alert" className="text-apoio text-ketchup">
                        {formulario.errors.conexao}
                    </p>
                )}
            </fieldset>
            <Campo
                rotulo="Endereço"
                ajuda={
                    formulario.data.conexao === 'usb'
                        ? 'Porta USB, ex.: /dev/usb/lp0.'
                        : 'IP da impressora na rede, ex.: 192.168.0.50.'
                }
                value={formulario.data.endereco}
                onChange={(evento) => formulario.setData('endereco', evento.target.value)}
                maxLength={120}
                autoComplete="off"
                spellCheck={false}
                required
                erro={formulario.errors.endereco}
            />
            <label className="flex flex-col gap-1">
                <span className="font-semibold">Largura do papel</span>
                <select
                    value={formulario.data.largura_mm}
                    onChange={(evento) => formulario.setData('largura_mm', evento.target.value)}
                    className={classeDoSelect}
                >
                    <option value="80">80 mm</option>
                    <option value="58">58 mm</option>
                </select>
                {formulario.errors.largura_mm && (
                    <span role="alert" className="text-apoio text-ketchup">
                        {formulario.errors.largura_mm}
                    </span>
                )}
            </label>
            <div className="flex gap-2">
                <Botao type="submit" variante="principal" disabled={formulario.processing}>
                    {impressora ? 'Salvar impressora' : 'Cadastrar impressora'}
                </Botao>
                {aoTerminar && <Botao onClick={aoTerminar}>Cancelar</Botao>}
            </div>
        </form>
    );
}

/** Uma impressora por ponto (H41 CA2). */
function Pontos({ impressoras, pontos }: Props) {
    const atual = (ponto: NomeDoPonto) => String(pontos.find((outro) => outro.ponto === ponto)?.impressora_id ?? '');
    const formulario = useForm({ caixa: atual('caixa'), balcao: atual('balcao'), cozinha: atual('cozinha') });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            caixa: dados.caixa ? Number(dados.caixa) : null,
            balcao: dados.balcao ? Number(dados.balcao) : null,
            cozinha: dados.cozinha ? Number(dados.cozinha) : null,
        }));
        formulario.put('/pontos-de-impressao', { preserveScroll: true });
    };
    return (
        <form onSubmit={salvar} aria-label="Pontos de impressão" className="flex flex-col gap-4">
            <h2 className="text-produto font-bold">Pontos de impressão</h2>
            {PONTOS.map(([ponto, nome, ajuda]) => (
                <label key={ponto} className="flex flex-col gap-1">
                    <span className="font-semibold">{nome}</span>
                    <select
                        value={formulario.data[ponto]}
                        onChange={(evento) => formulario.setData(ponto, evento.target.value)}
                        className={classeDoSelect}
                    >
                        <option value="">Sem impressora</option>
                        {impressoras.map((impressora) => (
                            <option key={impressora.id} value={impressora.id}>
                                {impressora.nome}
                            </option>
                        ))}
                    </select>
                    <span className="text-apoio text-chapa-suave">{ajuda}</span>
                    {(formulario.errors as Record<string, string>)[ponto] && (
                        <span role="alert" className="text-apoio text-ketchup">
                            {(formulario.errors as Record<string, string>)[ponto]}
                        </span>
                    )}
                </label>
            ))}
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                Salvar pontos
            </Botao>
        </form>
    );
}

/** Cada documento do caixa e do balcão liga e desliga sozinho (H42). */
function DocumentosAtivos({ ativos }: { ativos: string[] }) {
    const formulario = useForm({ documentos: ativos });
    const alternar = (documento: string, marcado: boolean) =>
        formulario.setData(
            'documentos',
            marcado
                ? [...formulario.data.documentos, documento]
                : formulario.data.documentos.filter((outro) => outro !== documento),
        );
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put('/documentos-ativos', { preserveScroll: true });
    };
    return (
        <form onSubmit={salvar} aria-label="Documentos impressos" className="flex flex-col gap-4">
            <h2 className="text-produto font-bold">Documentos impressos</h2>
            <p className="text-apoio text-chapa-suave">
                Só o documento marcado sai na impressora do ponto. A comanda da cozinha sai sempre.
            </p>
            {DOCUMENTOS.map(([ponto, documentos]) => (
                <fieldset key={ponto} className="flex flex-col gap-2">
                    <legend className="mb-1 font-semibold">{ponto}</legend>
                    {documentos.map(([documento, nome]) => (
                        <label key={documento} className="flex min-h-11 cursor-pointer items-center gap-3">
                            <input
                                type="checkbox"
                                checked={formulario.data.documentos.includes(documento)}
                                onChange={(evento) => alternar(documento, evento.target.checked)}
                                className="size-5 accent-(--color-chapa)"
                            />
                            {nome}
                        </label>
                    ))}
                </fieldset>
            ))}
            {formulario.errors.documentos && (
                <p role="alert" className="text-apoio text-ketchup">
                    {formulario.errors.documentos}
                </p>
            )}
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                Salvar documentos
            </Botao>
        </form>
    );
}

export default function Impressoras({ impressoras, pontos, documentos_ativos }: Props) {
    const [editando, setEditando] = useState<number | null>(null);
    return (
        <>
            <Head title="Impressoras" />
            <CabecalhoPagina
                titulo="Impressoras"
                apoio="Térmicas de 58 ou 80 mm. Mudar aqui não mexe na configuração geral da loja."
            />
            <div className="grid max-w-5xl gap-8 lg:grid-cols-2">
                <section aria-labelledby="impressoras-da-loja" className="flex flex-col gap-4">
                    <h2 id="impressoras-da-loja" className="text-produto font-bold">
                        Impressoras da loja
                    </h2>
                    {impressoras.length === 0 ? (
                        <Vazio titulo="Nenhuma impressora cadastrada.">
                            Cadastre a térmica do caixa e a da cozinha para ligar cada uma ao seu ponto.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col gap-3">
                            {impressoras.map((impressora) =>
                                editando === impressora.id ? (
                                    <li key={impressora.id} className="rounded-ui bg-papel p-4">
                                        <FormularioDaImpressora
                                            impressora={impressora}
                                            aoTerminar={() => setEditando(null)}
                                        />
                                    </li>
                                ) : (
                                    <li
                                        key={impressora.id}
                                        className="flex items-center justify-between gap-3 rounded-ui bg-papel p-4"
                                    >
                                        <span className="flex min-w-0 flex-col">
                                            <span className="font-semibold">{impressora.nome}</span>
                                            <span className="text-apoio break-all text-chapa-suave">
                                                {impressora.conexao === 'usb' ? 'USB' : 'Rede'}, {impressora.endereco},{' '}
                                                {impressora.largura_mm} mm
                                            </span>
                                        </span>
                                        <Botao
                                            aria-label={`Editar ${impressora.nome}`}
                                            onClick={() => setEditando(impressora.id)}
                                        >
                                            Editar
                                        </Botao>
                                    </li>
                                ),
                            )}
                        </ul>
                    )}
                    <div className="rounded-ui bg-papel p-4">
                        <FormularioDaImpressora />
                    </div>
                </section>
                <div className="flex flex-col gap-8 self-start">
                    <section className="rounded-ui bg-papel p-4">
                        <Pontos
                            key={JSON.stringify(pontos)}
                            impressoras={impressoras}
                            pontos={pontos}
                            documentos_ativos={documentos_ativos}
                        />
                    </section>
                    <section className="rounded-ui bg-papel p-4">
                        <DocumentosAtivos key={documentos_ativos.join()} ativos={documentos_ativos} />
                    </section>
                </div>
            </div>
        </>
    );
}

Impressoras.layout = naRetaguarda;

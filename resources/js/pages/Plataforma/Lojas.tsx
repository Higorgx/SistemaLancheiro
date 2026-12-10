import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import { CAMPO_ESCOLHA, ESTADOS, FAIXAS, type Faixa, faixaDa, type Saude, SeloDeSaude } from '@/components/plataforma';
import { CabecalhoPagina, Vazio } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';

interface LojaDaPlataforma {
    id: number;
    nome: string;
    criada_em: string;
    pessoas: number;
    cidade: string | null;
    ultimo_pedido: string | null;
    saude: Saude;
    plano: string | null;
    estado: string | null;
}

const semAcento = (texto: string) =>
    texto
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLowerCase();

export default function Lojas({ lojas }: { lojas: LojaDaPlataforma[] }) {
    const [busca, setBusca] = useState('');
    const [faixa, setFaixa] = useState<Faixa | ''>('');
    const [plano, setPlano] = useState('');
    // A visão geral leva direto às lojas de um estado (H157).
    const [estado, setEstado] = useState(() =>
        typeof window === 'undefined' ? '' : (new URLSearchParams(window.location.search).get('estado') ?? ''),
    );
    const planos = [...new Set(lojas.map((loja) => loja.plano).filter((nome): nome is string => Boolean(nome)))];
    const termo = semAcento(busca.trim());
    const visiveis = lojas.filter(
        (loja) =>
            (!termo || semAcento(`${loja.nome} ${loja.cidade ?? ''}`).includes(termo)) &&
            (!faixa || faixaDa(loja.saude) === faixa) &&
            (!plano || loja.plano === plano) &&
            (!estado || loja.estado === estado),
    );

    return (
        <>
            <Head title="Lojas da plataforma" />
            <CabecalhoPagina
                titulo="Lojas"
                apoio="Todas as lojas, da mais nova para a mais antiga. Uso e saúde vêm do retrato de cada hora."
            />
            {lojas.length === 0 ? (
                <Vazio titulo="Nenhuma loja cadastrada ainda.">As lojas aparecem aqui quando alguém se cadastra.</Vazio>
            ) : (
                <>
                    <div role="search" className="flex flex-wrap items-end gap-3">
                        <label className="flex min-w-64 flex-1 flex-col gap-1 sm:max-w-sm">
                            <span className="font-semibold">Buscar loja</span>
                            <input
                                type="search"
                                value={busca}
                                onChange={(evento) => setBusca(evento.target.value)}
                                placeholder="Nome ou cidade"
                                className={CAMPO_ESCOLHA}
                            />
                        </label>
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Saúde</span>
                            <select
                                value={faixa}
                                onChange={(evento) => setFaixa(evento.target.value as Faixa | '')}
                                className={CAMPO_ESCOLHA}
                            >
                                <option value="">Todas</option>
                                {(Object.keys(FAIXAS) as Faixa[]).map((chave) => (
                                    <option key={chave} value={chave}>
                                        {FAIXAS[chave].nome}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Plano</span>
                            <select
                                value={plano}
                                onChange={(evento) => setPlano(evento.target.value)}
                                className={CAMPO_ESCOLHA}
                            >
                                <option value="">Todos</option>
                                {planos.map((nome) => (
                                    <option key={nome} value={nome}>
                                        {nome}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Assinatura</span>
                            <select
                                value={estado}
                                onChange={(evento) => setEstado(evento.target.value)}
                                className={CAMPO_ESCOLHA}
                            >
                                <option value="">Todas</option>
                                {Object.entries(ESTADOS).map(([chave, nome]) => (
                                    <option key={chave} value={chave}>
                                        {nome}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <p aria-live="polite" className="min-h-11 content-center text-chapa-suave">
                            {visiveis.length === 1 ? '1 loja' : `${visiveis.length} lojas`}
                        </p>
                    </div>
                    {visiveis.length === 0 ? (
                        <Vazio titulo="Nenhuma loja com esse filtro." />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full min-w-[56rem] text-left">
                                <caption className="sr-only">
                                    Lojas cadastradas, da mais nova para a mais antiga
                                </caption>
                                <thead>
                                    <tr className="border-b border-linha text-apoio text-chapa-suave">
                                        <th scope="col" className="px-2 py-3 font-semibold">
                                            Loja
                                        </th>
                                        <th scope="col" className="px-2 py-3 font-semibold">
                                            Cidade
                                        </th>
                                        <th scope="col" className="px-2 py-3 font-semibold">
                                            Plano
                                        </th>
                                        <th scope="col" className="px-2 py-3 font-semibold">
                                            Último pedido
                                        </th>
                                        <th scope="col" className="px-2 py-3 font-semibold">
                                            Saúde
                                        </th>
                                        <th scope="col" className="px-2 py-3 font-semibold">
                                            Criada em
                                        </th>
                                        <th scope="col" className="px-2 py-3 text-right font-semibold">
                                            Pessoas
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {visiveis.map((loja) => (
                                        <tr key={loja.id} className="border-b border-linha align-top">
                                            <td className="px-2 py-3">
                                                <Link
                                                    href={`/plataforma/lojas/${loja.id}`}
                                                    className="font-bold underline underline-offset-4"
                                                >
                                                    {loja.nome}
                                                </Link>
                                            </td>
                                            <td className="px-2 py-3">{loja.cidade ?? '—'}</td>
                                            <td className="px-2 py-3">
                                                {loja.plano ?? '—'}
                                                {loja.estado && (
                                                    <span className="block text-apoio text-chapa-suave">
                                                        {ESTADOS[loja.estado] ?? loja.estado}
                                                    </span>
                                                )}
                                            </td>
                                            <td className="numeros px-2 py-3 whitespace-nowrap">
                                                {loja.ultimo_pedido ?? 'Nenhum'}
                                            </td>
                                            <td className="px-2 py-3">
                                                <SeloDeSaude saude={loja.saude} />
                                                {loja.saude.motivos.length > 0 && (
                                                    <p className="mt-1 text-apoio text-chapa-suave">
                                                        {loja.saude.motivos.join('; ')}
                                                    </p>
                                                )}
                                            </td>
                                            <td className="numeros px-2 py-3">{loja.criada_em}</td>
                                            <td className="numeros px-2 py-3 text-right">{loja.pessoas}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </>
            )}
        </>
    );
}

Lojas.layout = naPlataforma;

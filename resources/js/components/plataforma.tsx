import { Selo } from '@/components/ui';

export interface Saude {
    nota: number;
    motivos: string[];
}

export interface Registro {
    id: number;
    quando: string;
    pessoa: string;
    acao: string;
    loja: string | null;
    motivo: string;
    detalhes: Record<string, unknown>;
}

const ACOES: Record<string, string> = {
    equipe_incluir: 'Incluiu na equipe',
    equipe_alterar: 'Alterou acesso na equipe',
    plano_criar: 'Criou plano',
    plano_alterar: 'Alterou plano',
    funcionalidade_desligar: 'Desligou para todas as lojas',
    funcionalidade_religar: 'Religou para todas as lojas',
    excecao_criar: 'Criou exceção',
    plano_trocar: 'Trocou o plano da loja',
    suporte_abrir: 'Abriu sessão de suporte',
    suporte_tela: 'Viu tela na sessão de suporte',
};

/** Estado da assinatura com o nome que a equipe lê (H152 a H154). */
export const ESTADOS: Record<string, string> = {
    teste: 'Teste grátis',
    ativa: 'Ativa',
    em_atraso: 'Em atraso',
    restrita: 'Restrita',
    suspensa: 'Suspensa',
    cancelada: 'Cancelada',
};

export interface ItemDoCatalogo {
    chave: string;
    nome: string;
}

export interface Catalogo {
    funcionalidades: ItemDoCatalogo[];
    limites: ItemDoCatalogo[];
}

export const CAMPO_ESCOLHA = 'min-h-11 rounded-ui border-[1.5px] border-linha bg-papel px-3 focus-visible:border-chapa';

export type Faixa = 'boa' | 'atencao' | 'risco';

export const FAIXAS: Record<Faixa, { nome: string; selo: 'feita' | 'adiada' | 'bloqueada' }> = {
    boa: { nome: 'Boa', selo: 'feita' },
    atencao: { nome: 'Atenção', selo: 'adiada' },
    risco: { nome: 'Em risco', selo: 'bloqueada' },
};

export const faixaDa = (saude: Saude): Faixa => (saude.nota >= 70 ? 'boa' : saude.nota >= 40 ? 'atencao' : 'risco');

/** Nota de saúde da loja (H151) com a faixa escrita; a cor só reforça o texto. */
export function SeloDeSaude({ saude }: { saude: Saude }) {
    const faixa = FAIXAS[faixaDa(saude)];
    return (
        <Selo estado={faixa.selo}>
            {faixa.nome} · <span className="numeros">{saude.nota}</span>
        </Selo>
    );
}

/** Ações da equipe da plataforma, da mais nova para a mais antiga (H150, H151). */
export function TabelaDeAuditoria({ registros, comLoja = true }: { registros: Registro[]; comLoja?: boolean }) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full min-w-[40rem] text-left">
                <caption className="sr-only">Ações da equipe, da mais nova para a mais antiga</caption>
                <thead>
                    <tr className="border-b border-linha text-apoio text-chapa-suave">
                        <th scope="col" className="px-2 py-3 font-semibold">
                            Quando
                        </th>
                        <th scope="col" className="px-2 py-3 font-semibold">
                            Quem
                        </th>
                        <th scope="col" className="px-2 py-3 font-semibold">
                            Ação
                        </th>
                        {comLoja && (
                            <th scope="col" className="px-2 py-3 font-semibold">
                                Loja
                            </th>
                        )}
                        <th scope="col" className="px-2 py-3 font-semibold">
                            Motivo
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {registros.map((registro) => (
                        <tr key={registro.id} className="border-b border-linha align-top">
                            <td className="numeros px-2 py-3 whitespace-nowrap">{registro.quando}</td>
                            <td className="px-2 py-3">{registro.pessoa}</td>
                            <td className="px-2 py-3 font-semibold">{ACOES[registro.acao] ?? registro.acao}</td>
                            {comLoja && <td className="px-2 py-3">{registro.loja ?? '—'}</td>}
                            <td className="max-w-prose px-2 py-3">{registro.motivo}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}

import { Head, router } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Selo, Vazio, type Estado } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Documento {
    id: string;
    tipo: string;
    titulo: string;
    estado: 'pendente' | 'impresso' | 'falha' | 'descartado';
    quando: string;
    reimpressao: boolean;
}

interface Props {
    documentos: Documento[];
    so_proprios: boolean;
}

const ESTADOS: Record<Documento['estado'], [Estado, string]> = {
    pendente: ['pendente', 'Na fila'],
    impresso: ['feita', 'Impresso'],
    falha: ['bloqueada', 'Falhou'],
    descartado: ['adiada', 'Descartado'],
};

/** Documentos recentes, com reimpressão do que já saiu e "Tentar de novo" do que falhou (H46). */
export default function Impressoes({ documentos, so_proprios }: Props) {
    const opcoes = { preserveScroll: true };
    return (
        <>
            <Head title="Impressões" />
            <CabecalhoPagina
                titulo="Impressões"
                apoio={
                    so_proprios
                        ? 'Os documentos que você gerou. A reimpressão sai como cópia e fica registrada com seu nome.'
                        : 'Os 50 documentos mais recentes da loja. A reimpressão sai como cópia e fica registrada.'
                }
            />
            {documentos.length === 0 ? (
                <Vazio titulo="Nenhum documento ainda.">Comandas, pagamentos e fechamentos aparecem aqui.</Vazio>
            ) : (
                <ul className="flex max-w-3xl flex-col gap-3">
                    {documentos.map((documento) => {
                        const [estado, texto] = ESTADOS[documento.estado];
                        return (
                            <li
                                key={documento.id}
                                className="flex flex-wrap items-center justify-between gap-3 rounded-ui bg-papel p-4"
                            >
                                <span className="flex min-w-0 flex-col gap-1">
                                    <span className="font-semibold">{documento.titulo}</span>
                                    <span className="flex flex-wrap items-center gap-2 text-apoio text-chapa-suave">
                                        {documento.quando}
                                        <Selo estado={estado}>{texto}</Selo>
                                        {documento.reimpressao && <span>Reimpressão</span>}
                                    </span>
                                </span>
                                {documento.estado === 'impresso' && (
                                    <Botao
                                        aria-label={`Reimprimir ${documento.titulo}`}
                                        onClick={() =>
                                            router.post(`/impressoes/${documento.id}/reimpressao`, {}, opcoes)
                                        }
                                    >
                                        Reimprimir
                                    </Botao>
                                )}
                                {documento.estado === 'falha' && (
                                    <Botao
                                        variante="principal"
                                        aria-label={`Tentar de novo: ${documento.titulo}`}
                                        onClick={() =>
                                            router.post(`/impressoes/${documento.id}/nova-tentativa`, {}, opcoes)
                                        }
                                    >
                                        Tentar de novo
                                    </Botao>
                                )}
                            </li>
                        );
                    })}
                </ul>
            )}
        </>
    );
}

Impressoes.layout = naRetaguarda;

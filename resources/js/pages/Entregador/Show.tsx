import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Botao } from '@/components/ui';
import { reais } from '@/formatos';
import { noMapa, noWhatsApp, pagamento, type Endereco } from '@/pages/Entregas/Index';

interface EntregaNaRua {
    numero: string;
    status_entrega: string;
    situacao: string;
    entrega: Endereco | null;
    total_centavos: number;
    taxa_entrega_centavos: number;
    pagamento_previsto: 'pix_chave' | 'dinheiro' | 'cartao' | null;
    troco_para_centavos: number | null;
}

type Props = { terminou: true; numero: string } | { terminou: false; entrega: EntregaNaRua };

/** Link do entregador (H142): o pedido que ele leva, com "Saí" e "Entreguei". Abre sem login. */
export default function Entregador(props: Props) {
    const { url } = usePage();
    const [enviando, setEnviando] = useState(false);

    if (props.terminou) {
        return (
            <main className="mx-auto flex max-w-md flex-col gap-3 p-6">
                <Head title={`Pedido ${props.numero}`} />
                <h1 className="placa text-placa">Pedido {props.numero}</h1>
                <p role="status" className="text-produto font-semibold">
                    Entrega concluída. Este link não vale mais.
                </p>
            </main>
        );
    }

    const { entrega } = props;
    const saiu = entrega.status_entrega === 'saiu_para_entrega';
    const avancar = (acao: 'saiu' | 'entregue') => {
        setEnviando(true);
        router.put(url, { acao }, { preserveScroll: true, onFinish: () => setEnviando(false) });
    };
    const forma = pagamento(entrega);

    return (
        <main className="mx-auto flex max-w-md flex-col gap-5 p-6">
            <Head title={`Pedido ${entrega.numero}`} />
            <header>
                <h1 className="placa text-placa">Pedido {entrega.numero}</h1>
                <p className="text-chapa-suave">{saiu ? 'Saiu para entrega' : 'Aguardando a saída'}</p>
            </header>
            {entrega.entrega && (
                <address className="flex flex-col gap-2 text-produto not-italic">
                    <span className="font-semibold">{entrega.entrega.nome}</span>
                    <a href={noMapa(entrega.entrega)} target="_blank" rel="noreferrer" className="underline">
                        {entrega.entrega.logradouro}, {entrega.entrega.numero} — {entrega.entrega.bairro},{' '}
                        {entrega.entrega.cidade}
                    </a>
                    {entrega.entrega.referencia && <span>{entrega.entrega.referencia}</span>}
                    <span className="flex flex-wrap gap-4">
                        <a href={`tel:${entrega.entrega.telefone}`} className="font-semibold underline">
                            Ligar: {entrega.entrega.telefone}
                        </a>
                        <a
                            href={noWhatsApp(entrega.entrega.telefone)}
                            target="_blank"
                            rel="noreferrer"
                            className="font-semibold underline"
                        >
                            WhatsApp
                        </a>
                    </span>
                </address>
            )}
            <section aria-label="Cobrança" className="flex flex-col gap-1 rounded-ui bg-papel p-4">
                <p className="numeros flex justify-between text-produto font-bold">
                    <span>{entrega.situacao === 'paga' ? 'Total (já pago)' : 'A cobrar'}</span>
                    <span>{reais(entrega.total_centavos + entrega.taxa_entrega_centavos)}</span>
                </p>
                {forma && <p className="font-semibold">{forma}</p>}
            </section>
            <Botao
                variante="principal"
                className="min-h-14 w-full text-produto"
                disabled={enviando}
                onClick={() => avancar(saiu ? 'entregue' : 'saiu')}
            >
                {enviando ? 'Enviando…' : saiu ? 'Entreguei' : 'Saí'}
            </Botao>
        </main>
    );
}

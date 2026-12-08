import { Head } from '@inertiajs/react';

import { Botao, Campo, Comanda, Vazio } from '@/components/ui';
import { dinheiro } from '@/formatos';
import Operacao from '@/layouts/Operacao';

export default function PDV() {
    return (
        <Operacao>
            <Head title="PDV" />
            <div className="grid flex-1 grid-cols-1 gap-6 p-6 lg:grid-cols-[1fr_22rem]">
                <section aria-label="Produtos" className="flex flex-col gap-4">
                    <Campo rotulo="Buscar produto ou código" name="busca" type="search" autoComplete="off" disabled />
                    <Vazio titulo="Nenhum produto cadastrado.">Cadastre o primeiro para começar a vender.</Vazio>
                </section>
                <Comanda
                    numero="Pedido"
                    rotulo="Pedido em aberto"
                    rodape={
                        <p className="placa flex justify-between text-preco">
                            <span>Total</span>
                            <span>{dinheiro(0)}</span>
                        </p>
                    }
                >
                    <p className="text-chapa-suave">Nenhum item no pedido.</p>
                </Comanda>
            </div>
            <footer className="flex flex-wrap items-center gap-3 border-t border-linha bg-papel px-6 py-4">
                <Botao atalho="F2" className="min-h-14" disabled>
                    Dinheiro
                </Botao>
                <Botao atalho="F3" className="min-h-14" disabled>
                    Cartão
                </Botao>
                <Botao atalho="F4" className="min-h-14" disabled>
                    Pix
                </Botao>
                <Botao variante="destrutivo" className="min-h-14" disabled>
                    Cancelar pedido
                </Botao>
                <Botao variante="principal" atalho="F9" className="ml-auto min-h-14" disabled>
                    Receber {dinheiro(0)}
                </Botao>
            </footer>
        </Operacao>
    );
}

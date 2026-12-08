import { Head } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { useId } from 'react';

import { useTelaLarga } from '@/components/navegacao';
import { Botao, Comanda, NumeroAnimado, Vazio } from '@/components/ui';
import { reais } from '@/formatos';
import { naOperacao } from '@/layouts/Operacao';

export default function PDV() {
    const busca = useId();
    const larga = useTelaLarga();
    // ponytail: catálogo, pedido e pagamento entram com a F3 e a F4; por ora o pedido fica vazio.
    const total = 0;

    return (
        <>
            <Head title="PDV" />
            <div className="grid flex-1 grid-cols-1 gap-6 p-4 md:p-6 lg:grid-cols-[1fr_24rem]">
                <section aria-label="Produtos" className="flex flex-col gap-4">
                    <div className="flex flex-col gap-1">
                        <label htmlFor={busca} className="font-semibold">
                            Buscar produto ou código
                        </label>
                        <div className="relative">
                            <Search
                                aria-hidden
                                className="pointer-events-none absolute top-1/2 left-3 size-5 -translate-y-1/2 text-chapa-suave"
                            />
                            <input
                                id={busca}
                                type="search"
                                name="busca"
                                autoComplete="off"
                                spellCheck={false}
                                // No caixa (tela larga, com teclado) o operador digita o código assim que a
                                // tela abre. No celular, não: o teclado virtual cobriria a tela.
                                // eslint-disable-next-line jsx-a11y/no-autofocus
                                autoFocus={larga}
                                placeholder="Nome ou código…"
                                className="min-h-14 w-full rounded-ui border-2 border-chapa-suave bg-papel pr-3 pl-11 text-produto text-chapa transition-[border-color] duration-(--duracao-toque) ease-toque placeholder:text-chapa-suave hover:border-chapa focus-visible:border-azulejo"
                            />
                        </div>
                    </div>
                    <Vazio titulo="Nenhum produto cadastrado.">
                        Os produtos aparecem aqui em botões grandes, separados por categoria, assim que forem
                        cadastrados.
                    </Vazio>
                </section>
                <Comanda
                    numero="Pedido"
                    rotulo="Pedido em aberto"
                    rodape={
                        <p className="placa flex items-baseline justify-between text-preco">
                            <span>Total</span>
                            <span className="text-placa">
                                <NumeroAnimado valor={total} formato="dinheiro" />
                            </span>
                        </p>
                    }
                >
                    <p className="text-chapa-suave">Nenhum item no pedido.</p>
                </Comanda>
            </div>
            <footer className="sticky bottom-0 flex flex-wrap items-center gap-3 border-t border-linha bg-papel px-4 pt-3 pb-[max(0.75rem,env(safe-area-inset-bottom))] md:px-6">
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
                <Botao variante="principal" atalho="F9" className="min-h-14 md:ml-auto" disabled>
                    Receber {reais(total)}
                </Botao>
            </footer>
        </>
    );
}

PDV.layout = naOperacao;

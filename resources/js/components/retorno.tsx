// Retorno à pessoa (docs/design.md, 14): avisos rápidos e confirmação de ação destrutiva.

import * as Dialog from '@radix-ui/react-dialog';
import * as Toast from '@radix-ui/react-toast';
import { CircleAlert, CircleCheck, X } from 'lucide-react';
import { useRef, useSyncExternalStore, type ReactNode } from 'react';

import { Botao } from '@/components/ui';

interface AvisoRapido {
    id: number;
    texto: string;
    tom: 'sucesso' | 'erro';
}

let avisos: AvisoRapido[] = [];
let proximo = 1;
const ouvintes = new Set<() => void>();

function mudar(novos: AvisoRapido[]) {
    avisos = novos;
    ouvintes.forEach((avisar) => avisar());
}

/** Mostra um aviso rápido. Sucesso some sozinho; erro fica até a pessoa dispensar. */
export function avisar(texto: string, tom: AvisoRapido['tom'] = 'sucesso') {
    mudar([...avisos, { id: proximo++, texto, tom }]);
}

function assinar(avisar: () => void) {
    ouvintes.add(avisar);
    return () => ouvintes.delete(avisar);
}

/** Uma vez por moldura: o lugar onde os avisos rápidos aparecem. */
export function AvisosRapidos() {
    const lista = useSyncExternalStore(
        assinar,
        () => avisos,
        () => avisos,
    );

    return (
        <Toast.Provider swipeDirection="right" label="Avisos">
            {lista.map((aviso) => (
                <Toast.Root
                    key={aviso.id}
                    type={aviso.tom === 'erro' ? 'foreground' : 'background'}
                    duration={aviso.tom === 'erro' ? Infinity : 5000}
                    onOpenChange={(aberto) => !aberto && mudar(avisos.filter((item) => item.id !== aviso.id))}
                    data-tom={aviso.tom}
                    className={`flex items-center gap-3 rounded-ui border-l-[6px] bg-elevada px-4 py-3 text-chapa ring-1 ring-linha data-[state=closed]:animate-sai data-[state=open]:animate-sobe ${aviso.tom === 'erro' ? 'border-ketchup' : 'border-alface'}`}
                >
                    {aviso.tom === 'erro' ? (
                        <CircleAlert aria-hidden className="size-5 shrink-0 text-ketchup" />
                    ) : (
                        <CircleCheck aria-hidden className="size-5 shrink-0 text-alface" />
                    )}
                    <Toast.Description className="flex-1 font-semibold">{aviso.texto}</Toast.Description>
                    <Toast.Close
                        aria-label="Dispensar aviso"
                        className="pressiona inline-flex size-11 items-center justify-center rounded-ui text-chapa-suave hover:bg-balcao hover:text-chapa"
                    >
                        <X aria-hidden className="size-5" />
                    </Toast.Close>
                </Toast.Root>
            ))}
            <Toast.Viewport
                label="Avisos ({hotkey})"
                className="fixed right-0 bottom-0 z-50 flex w-full max-w-sm flex-col gap-2 p-4 pb-[max(1rem,env(safe-area-inset-bottom))] outline-none focus-visible:ring-3 focus-visible:ring-azulejo"
            />
        </Toast.Provider>
    );
}

interface ConfirmacaoProps {
    aberta: boolean;
    aoMudar: (aberta: boolean) => void;
    titulo: string;
    children: ReactNode;
    /** Verbo da ação destrutiva, no botão ketchup: "Sair mesmo assim". */
    confirmar: string;
    /** Botão seguro, que recebe o foco: "Continuar conectado". */
    cancelar: string;
    aoConfirmar: () => void;
    /** Ação que não destrói nada (abrir a loja): botão principal em vez do ketchup. */
    variante?: 'confirmar-destrutivo' | 'principal';
}

/**
 * Diálogo aberto sem Dialog.Trigger: o Radix não sabe a quem devolver o foco ao fechar, e ele cairia no
 * corpo da página. Devolve a quem tinha o foco quando o diálogo abriu.
 */
export function useFocoDeVolta() {
    const origem = useRef<HTMLElement | null>(null);
    return {
        onOpenAutoFocus: () => {
            origem.current = document.activeElement as HTMLElement | null;
        },
        onCloseAutoFocus: (evento: Event) => {
            if (!origem.current?.isConnected) return;
            evento.preventDefault();
            origem.current.focus();
        },
    };
}

/** Confirmação de ação destrutiva: o foco começa no botão seguro (docs/design.md, 14). */
export function Confirmacao({
    aberta,
    aoMudar,
    titulo,
    children,
    confirmar,
    cancelar,
    aoConfirmar,
    variante = 'confirmar-destrutivo',
}: ConfirmacaoProps) {
    const foco = useFocoDeVolta();
    return (
        <Dialog.Root open={aberta} onOpenChange={aoMudar}>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-40 bg-trilho/60 data-[state=closed]:animate-fundo-sai data-[state=open]:animate-fundo-entra" />
                <Dialog.Content
                    {...foco}
                    role="alertdialog"
                    className="fixed top-1/2 left-1/2 z-50 flex w-[min(32rem,calc(100vw-2rem))] -translate-1/2 flex-col gap-4 rounded-ui bg-elevada p-6 text-chapa ring-1 ring-linha data-[state=closed]:animate-sai data-[state=open]:animate-entra"
                >
                    <Dialog.Title className="placa text-secao">{titulo}</Dialog.Title>
                    <Dialog.Description asChild>
                        <div className="max-w-[60ch]">{children}</div>
                    </Dialog.Description>
                    <div className="flex flex-wrap justify-end gap-3 pt-2">
                        <Dialog.Close asChild>
                            <Botao>{cancelar}</Botao>
                        </Dialog.Close>
                        <Botao variante={variante} onClick={aoConfirmar}>
                            {confirmar}
                        </Botao>
                    </div>
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}

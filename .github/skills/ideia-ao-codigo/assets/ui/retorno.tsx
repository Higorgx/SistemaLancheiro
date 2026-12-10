// Retorno à pessoa: avisos rápidos (Radix Toast) e confirmação de ação destrutiva (Radix Dialog).

import * as Dialog from '@radix-ui/react-dialog';
import * as Toast from '@radix-ui/react-toast';
import { CircleAlert, CircleCheck, X } from 'lucide-react';
import { useSyncExternalStore, type ReactNode } from 'react';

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
                    className={`flex items-center gap-3 rounded-ui border-l-[6px] bg-elevada px-4 py-3 text-texto ring-1 ring-linha ${aviso.tom === 'erro' ? 'border-erro' : 'border-sucesso'}`}
                >
                    {aviso.tom === 'erro' ? (
                        <CircleAlert aria-hidden className="size-5 shrink-0 text-erro" />
                    ) : (
                        <CircleCheck aria-hidden className="size-5 shrink-0 text-sucesso" />
                    )}
                    <Toast.Description className="flex-1 font-semibold">{aviso.texto}</Toast.Description>
                    <Toast.Close
                        aria-label="Dispensar aviso"
                        className="inline-flex size-11 items-center justify-center rounded-ui text-suave hover:bg-fundo hover:text-texto"
                    >
                        <X aria-hidden className="size-5" />
                    </Toast.Close>
                </Toast.Root>
            ))}
            <Toast.Viewport
                label="Avisos ({hotkey})"
                className="fixed right-0 bottom-0 z-50 flex w-full max-w-sm flex-col gap-2 p-4 pb-[max(1rem,env(safe-area-inset-bottom))] outline-none focus-visible:ring-3 focus-visible:ring-foco"
            />
        </Toast.Provider>
    );
}

interface ConfirmacaoProps {
    aberta: boolean;
    aoMudar: (aberta: boolean) => void;
    titulo: string;
    children: ReactNode;
    /** Verbo da ação destrutiva, no botão de erro: "Sair mesmo assim". */
    confirmar: string;
    /** Botão seguro, que recebe o foco: "Continuar conectado". */
    cancelar: string;
    aoConfirmar: () => void;
}

/** Confirmação de ação destrutiva: o foco começa no botão seguro . */
export function Confirmacao({ aberta, aoMudar, titulo, children, confirmar, cancelar, aoConfirmar }: ConfirmacaoProps) {
    return (
        <Dialog.Root open={aberta} onOpenChange={aoMudar}>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-40 bg-[rgb(0_0_0/0.6)]" />
                <Dialog.Content
                    role="alertdialog"
                    className="fixed top-1/2 left-1/2 z-50 flex w-[min(32rem,calc(100vw-2rem))] -translate-1/2 flex-col gap-4 rounded-ui bg-elevada p-6 text-texto ring-1 ring-linha"
                >
                    <Dialog.Title className="text-secao font-bold">{titulo}</Dialog.Title>
                    <Dialog.Description asChild>
                        <div className="max-w-[60ch]">{children}</div>
                    </Dialog.Description>
                    <div className="flex flex-wrap justify-end gap-3 pt-2">
                        <Dialog.Close asChild>
                            <Botao>{cancelar}</Botao>
                        </Dialog.Close>
                        <Botao variante="confirmar-destrutivo" onClick={aoConfirmar}>
                            {confirmar}
                        </Botao>
                    </div>
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}

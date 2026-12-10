import * as Dialog from '@radix-ui/react-dialog';
import { router, useForm } from '@inertiajs/react';
import { Printer } from 'lucide-react';
import type { FormEvent } from 'react';
import { useEffect, useState } from 'react';

import { useFocoDeVolta } from '@/components/retorno';
import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';

export interface DocumentoComFalha {
    id: string;
    tipo: string;
    titulo: string;
    ultimo_erro: string | null;
    tentativas: number;
}

/** Descarte com Gerente ou Proprietário autorizando na hora e motivo (H45 CA2, RN-09). */
function Descarte({ documento, aoFechar }: { documento: DocumentoComFalha; aoFechar: () => void }) {
    const foco = useFocoDeVolta();
    const formulario = useForm({ email: '', senha: '', motivo: '' });
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.post(`/impressoes/${documento.id}/descarte`, { preserveScroll: true, onSuccess: aoFechar });
    };
    return (
        <Dialog.Root open onOpenChange={(aberta) => !aberta && aoFechar()}>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-40 bg-trilho/60" />
                <Dialog.Content
                    {...foco}
                    className="fixed top-1/2 left-1/2 z-50 flex w-[min(32rem,calc(100vw-2rem))] -translate-1/2 flex-col gap-4 rounded-ui bg-elevada p-6 text-chapa ring-1 ring-linha"
                >
                    <Dialog.Title className="placa text-secao">Descartar {documento.titulo}?</Dialog.Title>
                    <Dialog.Description>
                        O documento sai da fila sem imprimir. Gerente ou Proprietário autoriza agora, e o motivo fica na
                        auditoria.
                    </Dialog.Description>
                    <form onSubmit={enviar} className="flex flex-col gap-3">
                        <FocoNoPrimeiroErro erros={formulario.errors} />
                        <Campo
                            rotulo="Motivo"
                            value={formulario.data.motivo}
                            onChange={(evento) => formulario.setData('motivo', evento.target.value)}
                            maxLength={200}
                            required
                            erro={formulario.errors.motivo}
                        />
                        <Campo
                            rotulo="E-mail de quem autoriza"
                            type="email"
                            autoComplete="off"
                            value={formulario.data.email}
                            onChange={(evento) => formulario.setData('email', evento.target.value)}
                            required
                            erro={formulario.errors.email}
                        />
                        <Campo
                            rotulo="Senha de quem autoriza"
                            type="password"
                            autoComplete="off"
                            value={formulario.data.senha}
                            onChange={(evento) => formulario.setData('senha', evento.target.value)}
                            required
                            erro={formulario.errors.senha}
                        />
                        <div className="flex flex-wrap justify-end gap-3 pt-2">
                            <Dialog.Close asChild>
                                <Botao>Manter na fila</Botao>
                            </Dialog.Close>
                            <Botao type="submit" variante="confirmar-destrutivo" disabled={formulario.processing}>
                                Descartar documento
                            </Botao>
                        </div>
                    </form>
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}

/** Aviso de impressão que falhou, com "Tentar de novo" (H45 CA1, RF-18 CA4). Confere a fila a cada 10 s. */
export function FalhasDeImpressao({ falhas }: { falhas: DocumentoComFalha[] }) {
    const [descartando, setDescartando] = useState<DocumentoComFalha | null>(null);
    useEffect(() => {
        const conferir = setInterval(() => {
            if (navigator.onLine) router.reload({ only: ['impressoes_com_falha'] });
        }, 10_000);
        return () => clearInterval(conferir);
    }, []);
    if (falhas.length === 0) return null;
    return (
        <section
            role="alert"
            aria-labelledby="falhas-de-impressao"
            className="flex flex-col gap-3 rounded-ui bg-papel p-4 ring-2 ring-ketchup"
        >
            <h2 id="falhas-de-impressao" className="flex items-center gap-2 font-bold text-ketchup">
                <Printer aria-hidden className="size-5" />
                {falhas.length === 1 ? 'Um documento não imprimiu' : `${falhas.length} documentos não imprimiram`}
            </h2>
            <ul className="flex flex-col gap-3">
                {falhas.map((falha) => (
                    <li key={falha.id} className="flex flex-wrap items-center justify-between gap-3">
                        <span className="flex min-w-0 flex-col">
                            <span className="font-semibold">{falha.titulo}</span>
                            <span className="text-apoio text-chapa-suave">
                                {falha.ultimo_erro ?? 'Falha na impressora'} · {falha.tentativas}{' '}
                                {falha.tentativas === 1 ? 'tentativa' : 'tentativas'}
                            </span>
                        </span>
                        <span className="flex gap-2">
                            <Botao
                                variante="principal"
                                aria-label={`Tentar de novo: ${falha.titulo}`}
                                onClick={() =>
                                    router.post(`/impressoes/${falha.id}/nova-tentativa`, {}, { preserveScroll: true })
                                }
                            >
                                Tentar de novo
                            </Botao>
                            <Botao aria-label={`Descartar: ${falha.titulo}`} onClick={() => setDescartando(falha)}>
                                Descartar
                            </Botao>
                        </span>
                    </li>
                ))}
            </ul>
            {descartando && <Descarte documento={descartando} aoFechar={() => setDescartando(null)} />}
        </section>
    );
}

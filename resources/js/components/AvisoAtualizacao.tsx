import { useState } from 'react';

import { Aviso, Botao } from '@/components/ui';
import { aplicarAtualizacao, useAtualizacaoDisponivel } from '@/pwa';

/** Aviso de versão nova, adiada enquanto houver venda aberta ou pendente (RNF-16, H63). */
export default function AvisoAtualizacao() {
    const disponivel = useAtualizacaoDisponivel();
    const [motivo, setMotivo] = useState<'venda_aberta' | 'pendentes' | null>(null);

    if (!disponivel) {
        return null;
    }

    return (
        <Aviso
            tom="informacao"
            acao={
                <Botao
                    onClick={() =>
                        void aplicarAtualizacao().then((resultado) =>
                            setMotivo(resultado === 'aplicada' ? null : resultado),
                        )
                    }
                >
                    Atualizar agora
                </Botao>
            }
        >
            <p className="font-bold">Nova versão disponível.</p>
            <p>
                {motivo === 'venda_aberta'
                    ? 'Há uma venda aberta no PDV. A atualização fica para depois que ela for recebida ou cancelada.'
                    : motivo === 'pendentes'
                      ? 'Ainda há vendas a sincronizar. A atualização fica para quando elas forem enviadas.'
                      : 'As vendas a sincronizar continuam guardadas neste aparelho.'}
            </p>
        </Aviso>
    );
}

import { useState } from 'react';

import { Aviso, Botao } from '@/components/ui';
import { aplicarAtualizacao, useAtualizacaoDisponivel } from '@/pwa';

/** Aviso de versão nova, adiada enquanto houver venda pendente (RNF-16). */
export default function AvisoAtualizacao() {
    const disponivel = useAtualizacaoDisponivel();
    const [recusada, setRecusada] = useState(false);

    if (!disponivel) {
        return null;
    }

    return (
        <Aviso
            tom="informacao"
            acao={
                <Botao onClick={() => void aplicarAtualizacao().then((aplicada) => setRecusada(!aplicada))}>
                    Atualizar agora
                </Botao>
            }
        >
            <p className="font-bold">Nova versão disponível.</p>
            <p>
                {recusada
                    ? 'Ainda há vendas a sincronizar. A atualização fica para quando elas forem enviadas.'
                    : 'As vendas a sincronizar continuam guardadas neste aparelho.'}
            </p>
        </Aviso>
    );
}

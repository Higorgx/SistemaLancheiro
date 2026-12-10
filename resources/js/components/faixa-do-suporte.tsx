import { router, usePage } from '@inertiajs/react';

import { Aviso, Botao } from '@/components/ui';

/** Faixa da sessão de suporte em toda tela da loja (H155 CA3), com o botão de encerrar. */
export default function FaixaDoSuporte() {
    const { suporte } = usePage().props.auth;
    if (!suporte) return null;
    return (
        <Aviso
            tom="atencao"
            acao={
                <Botao variante="secundario" onClick={() => router.delete('/suporte')}>
                    Encerrar sessão
                </Botao>
            }
        >
            <p>
                Suporte do Lancheiro em {suporte.loja}, só leitura, termina às {suporte.ate}.
            </p>
        </Aviso>
    );
}

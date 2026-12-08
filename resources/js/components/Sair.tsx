import { Form } from '@inertiajs/react';

import { esquecerPaginasGuardadas } from '@/pwa';

/** Encerra a sessão e apaga a cópia do PDV guardada no aparelho. */
export default function Sair({ className }: { className: string }) {
    return (
        <Form action="/logout" method="post" className="flex" onBefore={() => void esquecerPaginasGuardadas()}>
            <button type="submit" className={className}>
                Sair
            </button>
        </Form>
    );
}

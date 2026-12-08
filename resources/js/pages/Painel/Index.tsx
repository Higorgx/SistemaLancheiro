import { Head } from '@inertiajs/react';

import { Vazio } from '@/components/ui';
import Retaguarda from '@/layouts/Retaguarda';

export default function Painel({ perfil }: { perfil: string | null }) {
    return (
        <Retaguarda titulo="Painel">
            <Head title="Painel" />
            {perfil && <p className="text-chapa-suave">Seu perfil nesta loja: {perfil}.</p>}
            <Vazio titulo="Nenhuma venda hoje.">O resumo do dia aparece aqui quando a loja começar a vender.</Vazio>
        </Retaguarda>
    );
}

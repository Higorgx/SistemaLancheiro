import { Head } from '@inertiajs/react';

import { Vazio } from '@/components/ui';
import Retaguarda from '@/layouts/Retaguarda';

export default function Painel() {
    return (
        <Retaguarda titulo="Painel">
            <Head title="Painel" />
            <Vazio titulo="Nenhuma venda hoje.">O resumo do dia aparece aqui quando a loja começar a vender.</Vazio>
        </Retaguarda>
    );
}

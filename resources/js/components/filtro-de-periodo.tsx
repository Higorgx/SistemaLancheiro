// Filtro de período dos relatórios: datas "de" e "até" na própria rota, como query.

import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Botao, Campo } from '@/components/ui';

export function FiltroDePeriodo({ rota, periodo }: { rota: string; periodo: { de: string; ate: string } }) {
    const [de, setDe] = useState(periodo.de);
    const [ate, setAte] = useState(periodo.ate);
    const filtrar = (evento: FormEvent) => {
        evento.preventDefault();
        router.get(rota, { de, ate }, { preserveScroll: true });
    };
    return (
        <form onSubmit={filtrar} className="flex flex-wrap items-end gap-3">
            <Campo rotulo="De" type="date" value={de} onChange={(evento) => setDe(evento.target.value)} />
            <Campo rotulo="Até" type="date" value={ate} onChange={(evento) => setAte(evento.target.value)} />
            <Botao type="submit">Ver período</Botao>
        </form>
    );
}

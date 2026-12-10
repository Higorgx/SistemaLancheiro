import { Link, usePage } from '@inertiajs/react';

import { Aviso, classesDeBotao } from '@/components/ui';

/** Faixa da assinatura no topo (H154). O teste só aparece para quem cuida da assinatura; atraso e
 * restrição aparecem para todos, porque mudam o que a equipe consegue fazer. Não se fecha. Na operação
 * (PDV, cozinha), o teste não aparece: o dono vê na retaguarda e o balcão fica livre. */
export default function FaixaDaAssinatura({ naOperacao = false }: { naOperacao?: boolean }) {
    const { assinatura, permissoes } = usePage().props.auth;
    if (!assinatura?.faixa) return null;
    const cuida = permissoes.includes('assinatura');
    if (assinatura.estado === 'teste' && (!cuida || naOperacao)) return null;
    const tom = assinatura.estado === 'teste' ? 'informacao' : assinatura.estado === 'em_atraso' ? 'atencao' : 'erro';
    return (
        <Aviso
            tom={tom}
            acao={
                cuida ? (
                    <Link href="/assinatura" className={classesDeBotao('secundario')}>
                        {assinatura.estado === 'teste' ? 'Escolher plano' : 'Ver assinatura'}
                    </Link>
                ) : undefined
            }
        >
            <p>{assinatura.faixa}</p>
        </Aviso>
    );
}

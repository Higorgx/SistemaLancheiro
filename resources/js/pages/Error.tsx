import { Head, Link } from '@inertiajs/react';

import { Aviso } from '@/components/ui';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const MENSAGENS: Record<number, { titulo: string; texto: string }> = {
    403: {
        titulo: 'Sem permissão',
        texto: 'Seu perfil não pode abrir esta tela. Peça acesso ao responsável pela loja.',
    },
    404: { titulo: 'Página não encontrada', texto: 'O endereço não existe ou não pertence à loja escolhida.' },
    419: { titulo: 'Sessão expirada', texto: 'A página ficou aberta por muito tempo. Recarregue e tente de novo.' },
    429: { titulo: 'Muitas tentativas', texto: 'Espere um minuto e tente de novo.' },
    503: {
        titulo: 'Sistema em manutenção',
        texto: 'O sistema volta em alguns minutos. As vendas do PDV continuam no aparelho.',
    },
};

const PADRAO = {
    titulo: 'Algo deu errado no servidor',
    texto: 'Tente de novo. Se continuar, avise o suporte com o horário do erro.',
};

export default function Error({ error }: Props) {
    const mensagem = MENSAGENS[error.status] ?? PADRAO;

    return (
        <main className="mx-auto flex min-h-dvh w-full max-w-3xl flex-col justify-center gap-6 px-6">
            <Head title={mensagem.titulo} />
            <p className="placa text-placa-g">{error.status}</p>
            <h1 className="placa text-placa">{mensagem.titulo}</h1>
            <Aviso
                tom={error.status >= 500 ? 'erro' : 'atencao'}
                acao={
                    <Link
                        href="/"
                        className="inline-flex min-h-11 items-center rounded-ui border-[1.5px] border-chapa bg-papel px-4 font-bold"
                    >
                        Voltar ao painel
                    </Link>
                }
            >
                {mensagem.texto}
            </Aviso>
        </main>
    );
}

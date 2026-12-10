import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { classesDeBotao } from '@/components/ui';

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
    410: {
        titulo: 'Loja indisponível no momento',
        texto: 'Esta loja não está recebendo pedidos pelo cardápio agora. Fale direto com ela.',
    },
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

/** Páginas de erro próprias: o número em letra de placa, o que houve e o caminho de volta. */
export default function Error({ error }: Props) {
    const mensagem = MENSAGENS[error.status] ?? PADRAO;
    const grave = error.status >= 500;

    return (
        <main id="conteudo" className="flex min-h-dvh animate-tela flex-col justify-center gap-6 px-6 py-12 md:px-16">
            <Head title={mensagem.titulo} />
            <p
                aria-hidden
                className={`placa text-[clamp(5rem,18vw,11rem)] leading-[0.85] ${grave ? 'text-ketchup' : 'text-chapa-suave'}`}
            >
                {error.status}
            </p>
            <h1 className="placa text-placa">{mensagem.titulo}</h1>
            <p role="status" className="max-w-[60ch] text-produto">
                {mensagem.texto}
            </p>
            <Link href="/" className={`${classesDeBotao('secundario')} self-start`}>
                <ArrowLeft aria-hidden className="size-5" />
                Voltar ao painel
            </Link>
        </main>
    );
}

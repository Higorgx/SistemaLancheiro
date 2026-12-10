import { Form, Head, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { Placa } from '@/pages/Auth/Login';

// O servidor só manda outro link para o mesmo e-mail depois de 60 s (passwords do framework);
// o botão espera o mesmo tempo para o clique nunca cair no vazio.
const ESPERA_EM_SEGUNDOS = 60;

/** Segundos até poder mandar de novo; zero quando liberado. */
function useEspera() {
    const [ate, setAte] = useState(0);
    const [agora, setAgora] = useState(() => Date.now());
    useEffect(() => {
        if (ate <= agora) return;
        const relogio = setInterval(() => setAgora(Date.now()), 1000);
        return () => clearInterval(relogio);
    }, [ate, agora]);
    const comecar = () => {
        setAgora(Date.now());
        setAte(Date.now() + ESPERA_EM_SEGUNDOS * 1000);
    };
    return [Math.max(0, Math.ceil((ate - agora) / 1000)), comecar] as const;
}

const CAIXA = 'min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 py-2 hover:border-chapa';

/**
 * Esqueci minha senha. O caminho comum é o link por e-mail; quem ligou o segundo fator troca também
 * pelo código do aplicativo; sem e-mail nem aplicativo, o pedido vai ao suporte.
 */
export default function EsqueciASenha() {
    // O link "Peça ajuda ao suporte" do código de login já chega com o pedido aberto.
    const suporte = typeof window !== 'undefined' && window.location.hash === '#suporte';
    const [espera, comecarEspera] = useEspera();
    const [enviado, setEnviado] = useState(false);
    return (
        <div className="grid min-h-dvh lg:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
            <Head title="Esqueci minha senha" />
            <Placa />
            <main id="conteudo" className="flex animate-tela flex-col justify-center gap-8 px-6 py-12 lg:px-16">
                <div className="flex max-w-md flex-col gap-2">
                    <h1 className="placa text-placa">Esqueci minha senha</h1>
                    <p>Mandamos um link para o seu e-mail. Ele vale por 60 minutos.</p>
                </div>
                <Form
                    action="/esqueci-a-senha"
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={() => {
                        setEnviado(true);
                        comecarEspera();
                    }}
                    className="flex w-full max-w-md flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <Campo
                                rotulo="E-mail"
                                name="email"
                                type="email"
                                autoComplete="username"
                                spellCheck={false}
                                required
                                erro={errors.email}
                            />
                            <Botao
                                type="submit"
                                variante="principal"
                                className="min-h-14 self-start"
                                disabled={processing || espera > 0}
                            >
                                {processing
                                    ? 'Mandando…'
                                    : espera > 0
                                      ? `Mandar de novo em ${espera} s`
                                      : enviado
                                        ? 'Mandar de novo'
                                        : 'Mandar link por e-mail'}
                            </Botao>
                            {enviado && (
                                <p role="status" className="rounded-ui border-l-[6px] border-alface bg-papel px-4 py-3">
                                    Pronto. Se o e-mail tiver conta, o link chega em instantes e vale por 60 minutos.
                                    Confira também a caixa de spam.
                                </p>
                            )}
                        </>
                    )}
                </Form>

                <details className="max-w-md">
                    <summary className="min-h-11 cursor-pointer py-2 font-semibold">
                        Tenho o aplicativo do segundo fator
                    </summary>
                    <Form
                        action="/esqueci-a-senha/codigo"
                        method="post"
                        resetOnError={['codigo', 'password', 'password_confirmation']}
                        className="mt-3 flex flex-col gap-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={errors} />
                                <Campo
                                    rotulo="E-mail"
                                    name="email"
                                    type="email"
                                    autoComplete="username"
                                    spellCheck={false}
                                    required
                                    erro={errors.email}
                                />
                                <Campo
                                    rotulo="Código do aplicativo"
                                    name="codigo"
                                    inputMode="numeric"
                                    autoComplete="one-time-code"
                                    pattern="[0-9]{6}"
                                    maxLength={6}
                                    required
                                    erro={errors.codigo}
                                />
                                <Campo
                                    rotulo="Nova senha"
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    erro={errors.password}
                                />
                                <Campo
                                    rotulo="Repita a nova senha"
                                    name="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                />
                                <Botao type="submit" className="self-start" disabled={processing}>
                                    {processing ? 'Trocando…' : 'Trocar a senha'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </details>

                <details id="suporte" open={suporte} className="max-w-md">
                    <summary className="min-h-11 cursor-pointer py-2 font-semibold">
                        Não tenho acesso ao e-mail nem ao aplicativo
                    </summary>
                    <p className="mt-2 text-chapa-suave">
                        O suporte confere quem você é e responde em 3 a 5 dias úteis, no contato que você deixar.
                    </p>
                    <Form
                        action="/pedidos-de-ajuda"
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="mt-3 flex flex-col gap-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Campo rotulo="Seu nome" name="nome" autoComplete="name" required erro={errors.nome} />
                                <Campo
                                    rotulo="Contato para a resposta"
                                    name="contato"
                                    ajuda="Um e-mail que você acessa ou um telefone com DDD."
                                    required
                                    erro={errors.contato}
                                />
                                <label className="flex flex-col gap-1">
                                    <span className="font-semibold">O que aconteceu</span>
                                    <textarea
                                        name="mensagem"
                                        required
                                        maxLength={2000}
                                        rows={4}
                                        placeholder="Ex.: perdi o celular e não acesso mais o e-mail da conta. A loja é a Lancheria do Zé."
                                        className={CAIXA}
                                        aria-invalid={errors.mensagem ? true : undefined}
                                    />
                                    {errors.mensagem && (
                                        <span className="text-apoio text-ketchup">{errors.mensagem}</span>
                                    )}
                                </label>
                                <Botao type="submit" className="self-start" disabled={processing}>
                                    {processing ? 'Enviando…' : 'Pedir ajuda ao suporte'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </details>

                <Link href="/login" className="font-semibold underline">
                    Voltar para o login
                </Link>
            </main>
        </div>
    );
}

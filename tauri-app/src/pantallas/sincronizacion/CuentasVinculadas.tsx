// CuentasVinculadas.tsx — Tarjeta "Mis cuentas vinculadas a grupos" de la pantalla Sincronización (Entrega 7).
// Un grupo por fila, con un selector para elegir la cuenta personal donde se registrará tu parte de cada gasto.
// Solo aparecen las cuentas que Rust devuelve para ese grupo (activas y de su misma moneda); aquí no se filtra nada.
// La elección se guarda solo en este dispositivo: el servidor nunca sabe qué cuenta usas (INV-16).
// Si no tienes cuentas en la moneda del grupo, se explica y se ofrece ir a Mis cuentas para crear una.
import { useState } from "react";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import type { GrupoVinculado } from "../../hooks/useBandejaSincronizacion";
import type { CuentaDto } from "../../tipos/cuenta";
import type { GrupoDto } from "../../tipos/grupo";
import type { ErrorApp } from "../../tipos/errores";

interface CuentasVinculadasProps {
  vinculos: GrupoVinculado[] | null;
  errorCarga: ErrorApp | null;                    // no se pudieron traer los grupos
  sinConexion: boolean;
  onAsociar: (grupoId: string, cuentaId: string) => Promise<number>; // devuelve cuántas partes se aplicaron
  onAsociada: (grupo: GrupoDto, cuenta: CuentaDto, aplicadas: number) => void;
  onReintentar: () => void;
  onIrAMisCuentas: () => void;
}

function CuentasVinculadas({
  vinculos,
  errorCarga,
  sinConexion,
  onAsociar,
  onAsociada,
  onReintentar,
  onIrAMisCuentas,
}: CuentasVinculadasProps) {
  // Grupo cuya cuenta se está guardando (null si ninguno)
  const [guardando, setGuardando] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function elegir(vinculo: GrupoVinculado, cuentaId: string) {
    const cuenta = vinculo.cuentas.find((c) => c.id === cuentaId);
    if (!cuenta) return;
    setGuardando(vinculo.grupo.id);
    setError(null);
    try {
      const aplicadas = await onAsociar(vinculo.grupo.id, cuentaId);
      onAsociada(vinculo.grupo, cuenta, aplicadas);
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setGuardando(null);
    }
  }

  let contenido;
  if (sinConexion && !vinculos) {
    contenido = (
      <p className="texto-tranquilo">
        Para ver tus grupos y elegir sus cuentas necesitas conexión. Las partes que lleguen no se pierden.
      </p>
    );
  } else if (errorCarga && !vinculos) {
    contenido = <MensajeError mensaje={errorCarga.mensaje} onReintentar={onReintentar} />;
  } else if (!vinculos) {
    contenido = <p className="texto-tranquilo">Cargando tus grupos…</p>;
  } else if (vinculos.length === 0) {
    contenido = (
      <p className="texto-tranquilo">Todavía no participas en grupos. Cuando te unas a uno, podrás elegir su cuenta aquí.</p>
    );
  } else {
    contenido = (
      <ul className="lista-personas">
        {vinculos.map((vinculo) => {
          const { grupo, cuentas } = vinculo;
          // Si la cuenta elegida ya no aparece entre las que sirven, el selector queda sin elección
          const valor = cuentas.some((c) => c.id === vinculo.cuentaId) ? (vinculo.cuentaId as string) : "";
          return (
            <li key={grupo.id} className="fila-bandeja">
              <span className="fila-bandeja-icono">
                <Icono nombre="grupo" tamano={19} />
              </span>
              <span className="fila-bandeja-datos">
                <strong>{grupo.nombre}</strong>
                <small>Moneda del grupo: {grupo.moneda}</small>
              </span>

              {cuentas.length === 0 ? (
                <span className="vinculo-sin-cuentas">
                  No tienes cuentas en {grupo.moneda}.
                  <button type="button" className="boton boton--secundario boton-chico" onClick={onIrAMisCuentas}>
                    Crear en Mis cuentas
                  </button>
                </span>
              ) : (
                <span className="filtro-desplegable vinculo-selector">
                  <select
                    value={valor}
                    onChange={(e) => elegir(vinculo, e.target.value)}
                    disabled={guardando !== null}
                    aria-label={`Cuenta para el grupo ${grupo.nombre}`}
                  >
                    <option value="" disabled>
                      Sin cuenta elegida
                    </option>
                    {cuentas.map((cuenta) => (
                      <option key={cuenta.id} value={cuenta.id}>
                        {cuenta.nombre} · {cuenta.moneda}
                      </option>
                    ))}
                  </select>
                  <Icono nombre="abajo" tamano={16} className="filtro-desplegable-flecha" />
                </span>
              )}
            </li>
          );
        })}
      </ul>
    );
  }

  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Mis cuentas vinculadas a grupos</h2>
          <p className="tarjeta-encabezado-subtitulo">
            Cada grupo usa una cuenta activa de su misma moneda. La elección se guarda solo en este dispositivo.
          </p>
        </div>
        <span className="icono-suave">
          <Icono nombre="billetera" />
        </span>
      </header>

      {error && <MensajeError mensaje={error} />}
      {contenido}

      <p className="nota-balances">
        <Icono nombre="info" tamano={15} />
        El cambio aplica a las partes que lleguen desde ahora. Lo que ya se registró se queda en su cuenta.
      </p>
    </section>
  );
}

export default CuentasVinculadas

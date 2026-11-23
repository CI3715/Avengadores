// SincronizacionPantalla.tsx — Pantalla "Sincronización" del espacio compartido (Entrega 7, RF-COM-10, RNF-17, ESC-09).
// Arriba: el estado ("Al día", "Sincronizando…", "Sin conexión"…), la última sincronización exitosa, el cursor
// y el botón "Sincronizar ahora". Debajo, tres cifras: gastos de grupo ya en tu libro, partes por asignar y gastos por enviar.
// Columna principal: partes pendientes de aplicar, la cuenta de cada grupo, gastos pendientes de envío y envíos rechazados.
// Lateral: la ayuda de privacidad, cómo funciona y la prueba de idempotencia (solo para la demostración).
// Sin conexión se sigue viendo lo guardado en este dispositivo (partes pendientes y cola).
// Rust decide todo (qué cuentas sirven, aplicar cada parte una sola vez, la cola y el cursor); aquí solo se muestra.
import { useEffect, useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import AccesoCompartido from "../../componentes/comunes/AccesoCompartido";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono, { type NombreIcono } from "../../componentes/comunes/Icono";
import PartesPendientes from "./PartesPendientes";
import CuentasVinculadas from "./CuentasVinculadas";
import GastosPorEnviar from "./GastosPorEnviar";
import EnviosRechazados from "./EnviosRechazados";
import PruebaIdempotencia from "./PruebaIdempotencia";
import { useSesion } from "../../hooks/useSesion";
import { TEXTO_ESTADO_SINCRONIZACION, useSincronizacion } from "../../hooks/useSincronizacion";
import { useBandejaSincronizacion } from "../../hooks/useBandejaSincronizacion";
import { formatearFechaHora } from "../../utilidades/fechas";
import "../amigos/amigos.css";
import "../grupos/grupos.css";
import "./sincronizacion.css";

interface SincronizacionPantallaProps {
  onAbrirGrupo: (grupoId: string) => void;
  onIrAMisCuentas: () => void;
}

function SincronizacionPantalla({ onAbrirGrupo, onIrAMisCuentas }: SincronizacionPantallaProps) {
  const { estado: estadoSesion, usuario, sesionVencida, abrirVentana, comprobarSesion } = useSesion();
  const conSesion = estadoSesion === "activa" && usuario !== null;
  // Con la sesión sin comprobar por falta de conexión, igual se muestra lo guardado en el dispositivo
  const verLocal = conSesion || estadoSesion === "sin-conexion";

  const {
    estado,
    ultimaSincronizacion,
    cursor,
    movimientosAplicados,
    partesPendientes,
    gastosEnCola,
    mensajeError,
    sincronizar,
  } = useSincronizacion();
  const bandeja = useBandejaSincronizacion(verLocal, conSesion);

  // Mensaje verde de la última acción; se borra solo a los pocos segundos
  const [aviso, setAviso] = useState<string | null>(null);
  useEffect(() => {
    if (!aviso) return;
    const temporizador = window.setTimeout(() => setAviso(null), 4500);
    return () => window.clearTimeout(temporizador);
  }, [aviso]);

  const sincronizando = estado === "sincronizando";
  const sinConexion = estado === "sin-conexion";

  let contenido;
  if (estadoSesion === "comprobando") {
    contenido = <p className="amigos-cargando">Comprobando tu sesión…</p>;
  } else if (!verLocal) {
    contenido = (
      <AccesoCompartido
        tipo={sesionVencida ? "vencida" : "sin-sesion"}
        titulo="Inicia sesión para sincronizar"
        descripcion="La sincronización trae a tu libro tu parte de los gastos de grupo. Tu libro personal funciona sin sesión."
        onIniciarSesion={() => abrirVentana("iniciar-sesion")}
        onReintentar={comprobarSesion}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else {
    // Las cifras usan las listas cuando ya están cargadas (son lo que se ve en pantalla)
    const porEnviar = bandeja.cola?.filter((g) => g.estado === "PENDIENTE") ?? [];
    const rechazados = bandeja.cola?.filter((g) => g.estado === "FALLIDO") ?? [];
    const cantidadPartes = bandeja.partes?.length ?? partesPendientes;
    const cantidadPorEnviar = bandeja.cola ? porEnviar.length : gastosEnCola;

    // Ícono de la franja de estado (el estado siempre va también en texto)
    const iconoEstado: NombreIcono = sinConexion
      ? "sin-conexion"
      : estado === "error"
        ? "alerta"
        : estado === "al-dia"
          ? "check"
          : "recargar";

    contenido = (
      <>
        {/* Estado de la sincronización, en una franja azul sólida */}
        <section className={`sincronizacion-estado sincronizacion-estado--${estado}`}>
          <span className="sincronizacion-estado-icono">
            <Icono nombre={iconoEstado} tamano={28} />
          </span>
          <div className="sincronizacion-estado-textos" aria-live="polite">
            <small>Estado de la sincronización</small>
            <h2>{TEXTO_ESTADO_SINCRONIZACION[estado]}</h2>
            <p>
              Última sincronización exitosa:{" "}
              <strong>{ultimaSincronizacion ? formatearFechaHora(ultimaSincronizacion) : "todavía no se ha sincronizado"}</strong>
            </p>
          </div>
          {cursor !== null && <span className="sincronizacion-cursor">Cursor {cursor}</span>}
        </section>

        {sinConexion && (
          <p className="aviso-sin-conexion" role="status">
            <Icono nombre="sin-conexion" tamano={18} />
            <span>
              <strong>Sin conexión con el servicio.</strong> Tu libro personal sigue funcionando. Los gastos de grupo que
              registres se enviarán cuando vuelva la conexión.
            </span>
          </p>
        )}
        {estado === "error" && mensajeError && <MensajeError mensaje={mensajeError} onReintentar={sincronizar} />}
        {aviso && (
          <p className="aviso-exito" role="status">
            <Icono nombre="check" tamano={16} />
            {aviso}
          </p>
        )}
        {bandeja.errorLocal && <MensajeError mensaje={bandeja.errorLocal.mensaje} onReintentar={bandeja.recargar} />}

        {/* Tres cifras: lo que ya llegó al libro, lo que espera una cuenta y lo que espera envío */}
        <div className="sincronizacion-cifras">
          <div className="tarjeta sincronizacion-cifra">
            <span>
              <Icono nombre="check" tamano={17} />
              Gastos de grupo en tu libro
            </span>
            <strong>{movimientosAplicados}</strong>
            <small>Cada parte se aplica una sola vez, aunque sincronices varias veces.</small>
          </div>
          <div className="tarjeta sincronizacion-cifra">
            <span>
              <Icono nombre="billetera" tamano={17} />
              Por asignar a una cuenta
            </span>
            <strong>{cantidadPartes}</strong>
            <small>Ninguna parte recibida se pierde.</small>
          </div>
          <div className="tarjeta sincronizacion-cifra">
            <span>
              <Icono nombre="recargar" tamano={17} />
              Pendientes de envío
            </span>
            <strong>{cantidadPorEnviar}</strong>
            <small>Se enviarán cuando vuelva la conexión.</small>
          </div>
        </div>

        <div className="sincronizacion-columnas">
          <div className="amigos-columna">
            {bandeja.partes && (
              <PartesPendientes
                partes={bandeja.partes}
                vinculos={bandeja.vinculos}
                onAbrirGrupo={onAbrirGrupo}
                onIrAMisCuentas={onIrAMisCuentas}
              />
            )}

            <CuentasVinculadas
              vinculos={bandeja.vinculos}
              errorCarga={bandeja.errorGrupos}
              sinConexion={!conSesion || bandeja.errorGrupos?.campo === "servidor"}
              onAsociar={bandeja.asociar}
              onAsociada={(grupo, cuenta, aplicadas) =>
                setAviso(
                  aplicadas > 0
                    ? `Listo: ${aplicadas} ${aplicadas === 1 ? "parte pendiente se aplicó" : "partes pendientes se aplicaron"} en ${cuenta.nombre}.`
                    : `Las partes de «${grupo.nombre}» se registrarán en ${cuenta.nombre} desde ahora.`,
                )
              }
              onReintentar={bandeja.recargar}
              onIrAMisCuentas={onIrAMisCuentas}
            />

            {bandeja.cola && <GastosPorEnviar gastos={porEnviar} />}

            {rechazados.length > 0 && (
              <EnviosRechazados
                gastos={rechazados}
                onDescartar={bandeja.descartar}
                onDescartado={(gasto) => setAviso(`Se descartó «${gasto.concepto}». Los demás envíos siguen igual.`)}
              />
            )}
          </div>

          {/* Lateral: privacidad, cómo funciona y la prueba para la demostración */}
          <aside className="amigos-columna">
            <div className="nota-privacidad-grupo">
              <Icono nombre="escudo" tamano={23} />
              <h3>Tu privacidad no viaja</h3>
              <p>
                El servidor solo te entrega tu parte de cada gasto compartido. Tus cuentas, saldos, tasas y la cuenta que
                eliges para cada grupo se quedan en este dispositivo.
              </p>
            </div>

            <section className="tarjeta tarjeta-amigos">
              <header className="tarjeta-encabezado">
                <h2 className="tarjeta-encabezado-titulo">¿Cómo funciona?</h2>
              </header>
              <ol className="pasos-sincronizacion">
                <li>
                  <b>01</b>
                  <p>Alguien registra un gasto en el grupo y el servidor prepara tu parte.</p>
                </li>
                <li>
                  <b>02</b>
                  <p>La app la recibe al sincronizar, desde donde quedó la última vez.</p>
                </li>
                <li>
                  <b>03</b>
                  <p>Si el grupo tiene cuenta elegida, se registra un gasto que no se puede corregir; si no, queda pendiente.</p>
                </li>
              </ol>
            </section>

            <PruebaIdempotencia deshabilitada={!conSesion || sincronizando || sinConexion} />
          </aside>
        </div>
      </>
    );
  }

  return (
    <>
      <CabeceraPagina
        titulo="Sincronización"
        subtitulo="Tu parte de los gastos de grupo llega a tu libro personal. La cuenta donde se registra nunca sale de este dispositivo."
      />
      <div className="page-contenido">
        {/* "Sincronizar ahora" arriba a la derecha */}
        {verLocal && (
          <div className="grupos-barra">
            <button
              type="button"
              className="boton boton--primario"
              onClick={() => sincronizar()}
              disabled={sincronizando}
              aria-busy={sincronizando}
            >
              <Icono nombre="recargar" />
              {sincronizando ? "Sincronizando…" : "Sincronizar ahora"}
            </button>
          </div>
        )}
        {contenido}
      </div>
    </>
  );
}

export default SincronizacionPantalla

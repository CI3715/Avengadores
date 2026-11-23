// BotonSincronizar.tsx — Botón "Sincronizar" de la cabecera, al lado del menú de usuario (Entrega 7 §2.4).
// Muestra el estado ("Al día", "Sincronizando…", "Sin conexión", "No se pudo sincronizar"), la fecha de la última
// sincronización exitosa y, si hay, cuántas cosas esperan algo de ti (partes por aplicar, gastos por enviar o rechazados).
// Al tocarlo sincroniza; con la sesión vencida abre "Iniciar sesión". Sin sesión no se muestra.
// Toda la lógica está en useSincronizacion; aquí solo se presenta.
import Icono from "../comunes/Icono";
import { TEXTO_ESTADO_SINCRONIZACION, useSincronizacion } from "../../hooks/useSincronizacion";
import { useSesion } from "../../hooks/useSesion";
import { formatearFechaHora } from "../../utilidades/fechas";

function BotonSincronizar() {
  const { estado, ultimaSincronizacion, partesPendientes, gastosEnCola, gastosRechazados, sincronizar } =
    useSincronizacion();
  const { abrirVentana } = useSesion();

  // Sin sesión no hay nada que sincronizar
  if (estado === "inactiva") return null;

  const sincronizando = estado === "sincronizando";
  const vencida = estado === "sesion-vencida";
  const porRevisar = partesPendientes + gastosEnCola + gastosRechazados;

  // Texto corto (el mensaje completo de sesión vencida ya aparece en la franja amarilla de la cabecera)
  const textoEstado = vencida ? "Sesión vencida" : TEXTO_ESTADO_SINCRONIZACION[estado];
  const textoFecha = ultimaSincronizacion
    ? `Última: ${formatearFechaHora(ultimaSincronizacion)}`
    : "Aún no se ha sincronizado";

  function alTocar() {
    if (vencida) {
      abrirVentana("iniciar-sesion");
    } else {
      sincronizar();
    }
  }

  return (
    <button
      type="button"
      className={`boton-sincronizar boton-sincronizar--${estado}`}
      onClick={alTocar}
      disabled={sincronizando}
      aria-busy={sincronizando}
      title={vencida ? "Inicia sesión de nuevo para sincronizar" : "Sincronizar ahora"}
    >
      <span className="boton-sincronizar-icono">
        <Icono nombre={estado === "sin-conexion" ? "sin-conexion" : "recargar"} tamano={17} />
      </span>
      {/* aria-live: quien usa lector de pantalla escucha cuando cambia el estado */}
      <span className="boton-sincronizar-textos" aria-live="polite">
        <strong>{textoEstado}</strong>
        <small>{textoFecha}</small>
      </span>
      {porRevisar > 0 && (
        <span className="boton-sincronizar-contador" aria-label={`${porRevisar} pendientes por revisar`}>
          {porRevisar}
        </span>
      )}
    </button>
  );
}

export default BotonSincronizar

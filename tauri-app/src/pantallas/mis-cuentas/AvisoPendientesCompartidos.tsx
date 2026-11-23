// AvisoPendientesCompartidos.tsx — Aviso de Mis cuentas "Hay movimientos compartidos por revisar" (Entrega 7).
// Cuenta las partes de gastos de grupo que esperan una cuenta, los gastos por enviar y los rechazados,
// y lleva a la pantalla Sincronización con "Ver pendientes". Solo aparece con sesión y si hay algo pendiente.
// Los números vienen de useSincronizacion (los da Rust); aquí solo se arman los textos.
import Icono from "../../componentes/comunes/Icono";
import { useSincronizacion } from "../../hooks/useSincronizacion";

interface AvisoPendientesCompartidosProps {
  onIrASincronizacion: () => void;
}

function AvisoPendientesCompartidos({ onIrASincronizacion }: AvisoPendientesCompartidosProps) {
  const { estado, partesPendientes, gastosEnCola, gastosRechazados } = useSincronizacion();

  if (estado === "inactiva" || partesPendientes + gastosEnCola + gastosRechazados === 0) return null;

  // Solo se nombra lo que tiene pendientes, ej. "2 por asignar a una cuenta · 1 gasto por enviar"
  const partes = [
    partesPendientes > 0 ? `${partesPendientes} por asignar a una cuenta` : null,
    gastosEnCola > 0 ? `${gastosEnCola} ${gastosEnCola === 1 ? "gasto por enviar" : "gastos por enviar"}` : null,
    gastosRechazados > 0
      ? `${gastosRechazados} ${gastosRechazados === 1 ? "envío rechazado" : "envíos rechazados"}`
      : null,
  ].filter(Boolean);

  return (
    <section className="aviso-pendientes" role="status">
      <span className="icono-suave">
        <Icono nombre="recargar" tamano={18} />
      </span>
      <p>
        <strong>Hay movimientos compartidos por revisar.</strong>
        <span>{partes.join(" · ")}</span>
      </p>
      <button type="button" className="boton boton--secundario" onClick={onIrASincronizacion}>
        Ver pendientes
        <Icono nombre="siguiente" tamano={14} />
      </button>
    </section>
  );
}

export default AvisoPendientesCompartidos

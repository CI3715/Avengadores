import Icono from "../../componentes/comunes/Icono";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";
import { mostrarMes, mostrarMonto } from "./presentacionPresupuesto";
import "./presupuestos.css";

interface AvisosPresupuestoProps {
  movimiento: MovimientoDetalleDto;
  errorRecarga: boolean;
  onCerrar: () => void;
}

export default function AvisosPresupuesto({ movimiento, errorRecarga, onCerrar }: AvisosPresupuestoProps) {
  const { avisos_presupuesto, advertencia_presupuesto } = movimiento;
  if (!errorRecarga && !advertencia_presupuesto && avisos_presupuesto.length === 0) return null;

  return (
    <section className="presupuesto-aviso" aria-label="Resultado del registro">
      <Icono nombre="alerta" tamano={17} />
      <div className="presupuesto-aviso-texto" role="status">
        <strong>Movimiento registrado.</strong>
        {avisos_presupuesto.length > 0 && (
          <ul>
            {avisos_presupuesto.map(({ categoria_id, nombre_categoria, anio_mes, moneda, aviso }) => (
              <li key={`${categoria_id}-${anio_mes}`}>
                <strong>{nombre_categoria} · {mostrarMes(anio_mes)}</strong>
                {" · "}
                {aviso === "CercaDelLimite" ? "Alcanzaste el umbral de aviso del presupuesto."
                  : `Superaste el límite por ${mostrarMonto(aviso.Excedido.monto_excedido, moneda, aviso.Excedido.monto_excedido_formateado)}.`}
              </li>
            ))}
          </ul>
        )}
        {advertencia_presupuesto && <p><strong>Advertencia de presupuesto:</strong> {advertencia_presupuesto}</p>}
        {errorRecarga && <p>Falló la actualización de la pantalla. Puedes reintentar la consulta.</p>}
      </div>
      <button
        type="button"
        className="boton boton--secundario presupuesto-aviso-cerrar"
        onClick={onCerrar}
        aria-label="Cerrar aviso del movimiento"
      >
        <Icono nombre="cerrar" tamano={14} />
      </button>
    </section>
  );
}

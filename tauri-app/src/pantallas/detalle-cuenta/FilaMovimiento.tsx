// FilaMovimiento.tsx — Fila de un movimiento en el detalle de la cuenta: categoría, fecha, tipo, nota, monto con signo, la marca "- Corregido" y el botón "Corregir".
// El monto es monto_formateado tal como lo entrega el núcleo; aquí solo se le antepone + o − según el tipo (no se calcula nada).
// La única acción posible es "Corregir": no hay opción para editar ni eliminar (INV-04).
// Entrega 7: tu parte de un gasto de grupo (es_de_grupo, lo dice el núcleo) se muestra como "Grupo · Concepto" con la etiqueta
// "Gasto de grupo" y no ofrece "Corregir". Si todavía puedes entrar al grupo, ofrece "Ver en el grupo".
import Icono from "../../componentes/comunes/Icono";
import { formatearFecha } from "../../utilidades/fechas";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";

interface FilaMovimientoProps {
  movimiento: MovimientoDetalleDto;
  onCorregir: (movimiento: MovimientoDetalleDto) => void; // abre la ventana de corrección para este movimiento
  onVerGrupo?: (grupoId: string) => void;                 // solo si todavía eres miembro del grupo del gasto
}

function FilaMovimiento({ movimiento, onCorregir, onVerGrupo }: FilaMovimientoProps) {
  const esGasto = movimiento.tipo === "Gasto";
  const esAjuste = movimiento.tipo === "Ajuste";
  // Si es ajuste, un delta que empiece por "-" disminuye el saldo; si no, suma a favor del saldo
  const esAjusteNegativo = esAjuste && movimiento.monto_vigente.startsWith("-");
  const esNegativo = esGasto || esAjusteNegativo;

  // Gasto de grupo: el título es "Grupo · Concepto" y nunca se corrige
  if (movimiento.es_de_grupo) {
    const grupoId = movimiento.grupo_id;
    return (
      <li className="movimiento movimiento--grupo">
        <div className="movimiento-datos">
          <p className="movimiento-categoria">
            {movimiento.descripcion || movimiento.categoria_nombre}
            <span className="etiqueta-gasto-grupo">
              <Icono nombre="grupo" tamano={12} />
              Gasto de grupo
            </span>
          </p>
          <p className="movimiento-detalle">{formatearFecha(movimiento.fecha)} · Tu parte del gasto · No se corrige</p>
        </div>

        <div className="movimiento-lado">
          <span className="movimiento-monto monto movimiento-monto--gasto">− {movimiento.monto_formateado}</span>
          {grupoId && onVerGrupo && (
            <button type="button" className="boton-corregir" onClick={() => onVerGrupo(grupoId)}>
              Ver en el grupo
            </button>
          )}
        </div>
      </li>
    );
  }

  return (
    <li className={`movimiento ${esAjuste ? "movimiento--ajuste" : ""}`}>
      <div className="movimiento-datos">
        {/* Primera línea: categoría y, si aplica, la marca de corregido */}
        <p className="movimiento-categoria">
          {movimiento.categoria_nombre}
          {movimiento.corregido && <span className="marca marca--corregido">- Corregido</span>}
        </p>
        {/* Segunda línea: fecha y tipo */}
        <p className="movimiento-detalle">
          {formatearFecha(movimiento.fecha)} · {esAjuste ? "Ajuste contable" : movimiento.tipo}
        </p>
        {/* La nota o detalle explicativo del ajuste */}
        {movimiento.descripcion && <p className="movimiento-nota">{movimiento.descripcion}</p>}
      </div>

      {/* Lado derecho: monto y botón para corregir */}
      <div className="movimiento-lado">
        {/* Negativo en rojo con "−", positivo en verde con "+" */}
        <span
          className={
            esNegativo
              ? "movimiento-monto monto movimiento-monto--gasto"
              : "movimiento-monto monto movimiento-monto--ingreso"
          }
        >
          {esNegativo ? "− " : "+ "}
          {movimiento.monto_formateado}
        </span>

        {/* Los ajustes no se corrigen directamente; siempre se corrige el movimiento original */}
        {!esAjuste && (
          <button type="button" className="boton-corregir" onClick={() => onCorregir(movimiento)}>
            Corregir
          </button>
        )}
      </div>
    </li>
  );
}

export default FilaMovimiento;

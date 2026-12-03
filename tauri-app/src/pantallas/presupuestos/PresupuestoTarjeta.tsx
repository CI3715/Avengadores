import Icono from "../../componentes/comunes/Icono";
import type { PresupuestoMesResumen } from "../../tipos/sugerenciasTipos";
import type { AccionPresupuesto } from "./ModalPresupuesto";
import { mostrarMes, mostrarMonto } from "./presentacionPresupuesto";

interface PresupuestoTarjetaProps {
  presupuesto: PresupuestoMesResumen;
  nombrePadre?: string;
  mostrarAcciones: boolean;
  monedaDisponible: boolean;
  onAccion: (accion: AccionPresupuesto) => void;
}

export default function PresupuestoTarjeta({
  presupuesto, nombrePadre, mostrarAcciones, monedaDisponible, onAccion,
}: PresupuestoTarjetaProps) {
  const { estado, porcentaje, gastado, moneda, tasas_faltantes } = presupuesto;
  const excedido = typeof estado === "object" && estado !== null ? estado.Excedido.monto_excedido : null;
  const etiqueta = estado === "EnOrden" ? "En orden"
    : estado === "CercaDelLimite" ? "Cerca del límite"
    : excedido !== null ? "Excedido" : "Avance no disponible";
  const claseEstado = estado === "EnOrden" ? "en-orden"
    : estado === "CercaDelLimite" ? "cerca"
    : excedido !== null ? "excedido" : "sin-avance";

  return (
    <article className="tarjeta presupuesto-tarjeta">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">
            {nombrePadre && `${nombrePadre} › `}{presupuesto.nombre_categoria}
          </h2>
          <p className="texto-explicativo">{mostrarMes(presupuesto.anio_mes)} · {moneda}</p>
        </div>
        <div className="presupuesto-insignias">
          {presupuesto.archivada && <span className="insignia insignia--neutra">Categoría archivada</span>}
          <span className={`insignia presupuesto-estado presupuesto-estado--${claseEstado}`}>{etiqueta}</span>
        </div>
      </header>

      <dl className="presupuesto-datos">
        <div><dt>Monto límite</dt><dd className="monto">{mostrarMonto(presupuesto.monto_limite, moneda)}</dd></div>
        <div><dt>Monto gastado</dt><dd className="monto">{gastado === null ? "No disponible" : mostrarMonto(gastado, moneda)}</dd></div>
        <div><dt>Umbral de aviso</dt><dd>{presupuesto.umbral_porcentaje} %</dd></div>
      </dl>

      {porcentaje !== null && (
        <div className={`presupuesto-avance presupuesto-estado--${claseEstado}`}>
          <div><span>Consumido</span><strong>{porcentaje} %</strong></div>
          <progress
            max={100}
            value={Math.min(porcentaje, 100)}
            aria-label={`Avance de ${presupuesto.nombre_categoria}`}
            aria-valuetext={`${porcentaje} por ciento consumido`}
          />
          {excedido !== null && <p>Excedente: <strong className="monto">{mostrarMonto(excedido, moneda)}</strong></p>}
        </div>
      )}

      {tasas_faltantes.length > 0 && (
        <div className="presupuesto-tasas">
          <Icono nombre="alerta" tamano={17} />
          <div>
            <strong>Faltan tasas para calcular el avance</strong>
            <ul>{tasas_faltantes.map((tasa) => <li key={tasa}>{tasa}</li>)}</ul>
          </div>
        </div>
      )}

      {mostrarAcciones && (
        <div className="presupuesto-acciones">
          {!presupuesto.archivada && (
            <button
              type="button"
              className="boton boton--secundario"
              onClick={() => onAccion({ tipo: "definir", presupuesto })}
              disabled={!monedaDisponible}
            >
              Modificar
            </button>
          )}
          <button type="button" className="boton boton--secundario" onClick={() => onAccion({ tipo: "quitar", presupuesto })}>
            Quitar
          </button>
        </div>
      )}
    </article>
  );
}

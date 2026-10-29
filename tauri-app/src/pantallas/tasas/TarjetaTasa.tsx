// TarjetaTasa.tsx — Tarjeta con la tasa vigente de un par (ej. USD → VES): código y nombre de la moneda,
// valor ("Bs. 887,00 por 1 USD"), variación respecto a la tasa anterior, fuente, fecha y la marca "Usada en tu patrimonio".
// Al hacer clic abre el historial de ese par. La tasa vigente, el valor formateado y la variación los entrega el núcleo.
import Icono from "../../componentes/comunes/Icono";
import InsigniaVariacion from "./InsigniaVariacion";
import { valorTasaParaMostrar } from "./valorTasa";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaHistorialDto } from "../../tipos/tasa";
import type { MonedaDto } from "../../tipos/moneda";

interface TarjetaTasaProps {
  tasa: TasaHistorialDto;      // tasa vigente del par
  origen?: MonedaDto;          // datos de la moneda de origen (nombre), si están en el catálogo
  simboloDestino: string;      // símbolo de la moneda de destino, ej. "Bs."
  usadaEnPatrimonio: boolean;  // true si el núcleo usó esta tasa para calcular el patrimonio de hoy
  onAbrir: () => void;         // abre el historial del par
}

function TarjetaTasa({ tasa, origen, simboloDestino, usadaEnPatrimonio, onAbrir }: TarjetaTasaProps) {
  return (
    // Toda la tarjeta es un botón para que se pueda abrir con clic o con el teclado
    <button type="button" className="tarjeta tarjeta-tasa" onClick={onAbrir}>
      {/* Encabezado: código de la moneda en un cuadro, nombre, par y (si llega) la variación */}
      <span className="tarjeta-tasa-cabecera">
        <span className="tarjeta-tasa-codigo">{tasa.moneda_origen}</span>
        <span className="tarjeta-tasa-titulos">
          <span className="tarjeta-tasa-nombre">{origen?.nombre ?? tasa.moneda_origen}</span>
          <span className="tarjeta-tasa-par">
            {tasa.moneda_origen} → {tasa.moneda_destino}
          </span>
        </span>
        <InsigniaVariacion tasa={tasa} />
      </span>

      {/* Valor: cuántas unidades de destino vale 1 unidad de origen */}
      <span className="tarjeta-tasa-valor monto">{valorTasaParaMostrar(tasa, simboloDestino)}</span>
      <span className="tarjeta-tasa-unidad">por 1 {tasa.moneda_origen}</span>

      {/* Pie: de dónde salió, a qué día corresponde y si se está usando en el patrimonio */}
      <span className="tarjeta-tasa-pie">
        {tasa.fuente} · {formatearFecha(tasa.fecha)}
        {usadaEnPatrimonio && (
          <span className="insignia insignia--neutra tarjeta-tasa-usada">
            <Icono nombre="patrimonio" tamano={12} />
            Usada en tu patrimonio
          </span>
        )}
      </span>
    </button>
  );
}

export default TarjetaTasa

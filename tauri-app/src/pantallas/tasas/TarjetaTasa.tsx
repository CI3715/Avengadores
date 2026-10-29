// TarjetaTasa.tsx — Tarjeta con la tasa vigente de un par (ej. USD → VES): código y nombre de la moneda,
// valor ("Bs. 887,00 por 1 USD"), fuente y fecha. La tasa vigente la decide el núcleo (es la primera que entrega para cada par).
// Pendiente de backend: la variación respecto a la tasa anterior y la marca "Usada en tu patrimonio".
import { formatearDecimal } from "../../utilidades/formatoDecimal";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaHistorialDto } from "../../tipos/tasa";
import type { MonedaDto } from "../../tipos/moneda";

interface TarjetaTasaProps {
  tasa: TasaHistorialDto;      // tasa vigente del par
  origen?: MonedaDto;          // datos de la moneda de origen (nombre), si están en el catálogo
  simboloDestino: string;      // símbolo de la moneda de destino, ej. "Bs."
}

function TarjetaTasa({ tasa, origen, simboloDestino }: TarjetaTasaProps) {
  return (
    <article className="tarjeta tarjeta-tasa">
      {/* Encabezado: código de la moneda en un cuadro, nombre y par */}
      <header className="tarjeta-tasa-cabecera">
        <span className="tarjeta-tasa-codigo">{tasa.moneda_origen}</span>
        <div className="tarjeta-tasa-titulos">
          <p className="tarjeta-tasa-nombre">{origen?.nombre ?? tasa.moneda_origen}</p>
          <p className="tarjeta-tasa-par">
            {tasa.moneda_origen} → {tasa.moneda_destino}
          </p>
        </div>
      </header>

      {/* Valor: cuántas unidades de destino vale 1 unidad de origen */}
      <p className="tarjeta-tasa-valor monto">
        {simboloDestino} {formatearDecimal(tasa.valor)}
      </p>
      <p className="tarjeta-tasa-unidad">por 1 {tasa.moneda_origen}</p>

      {/* Pie: de dónde salió y a qué día corresponde */}
      <footer className="tarjeta-tasa-pie">
        {tasa.fuente} · {formatearFecha(tasa.fecha)}
      </footer>
    </article>
  );
}

export default TarjetaTasa

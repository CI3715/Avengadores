// GraficoDistribucion.tsx — Tarjeta "Distribución por cuenta" de "Mis cuentas": gráfico circular (SVG propio, sin librerías)
// con la parte del subtotal de una moneda que tiene cada cuenta. Se elige la moneda con botones (VES, USD, USDT…).
// Los porcentajes los calcula el núcleo (campo `distribucion` de listar_cuentas): la interfaz solo los usa para dibujar los arcos.
// El núcleo solo reparte saldos positivos: si una moneda no tiene ninguno, se ve el anillo gris y un aviso.
import { useState } from "react";
import FiltroOpciones from "../../componentes/comunes/FiltroOpciones";
import type { CuentaDto, DistribucionMonedaDto, SubtotalMonedaDto } from "../../tipos/cuenta";

// Medidas del anillo dentro de un cuadro de 100 x 100
const RADIO = 40;
const GROSOR = 14;
// Cantidad de colores definidos en variables.css (--grafico-1 … --grafico-6)
const CANTIDAD_COLORES = 6;

// Color de la porción número `indice` (se repiten si hay más cuentas que colores)
function colorPorcion(indice: number): string {
  return `var(--grafico-${(indice % CANTIDAD_COLORES) + 1})`;
}

interface GraficoDistribucionProps {
  cuentas: CuentaDto[];
  subtotales: SubtotalMonedaDto[];
  distribucion?: DistribucionMonedaDto[]; // porcentajes del núcleo; no trae las monedas sin saldos positivos
}

function GraficoDistribucion({ cuentas, subtotales, distribucion }: GraficoDistribucionProps) {
  // Moneda elegida ("" = todavía no elegida: se usa la primera que tenga cuentas)
  const [moneda, setMoneda] = useState("");
  const monedaElegida = subtotales.some((s) => s.moneda === moneda) ? moneda : subtotales[0]?.moneda ?? "";

  const subtotal = subtotales.find((s) => s.moneda === monedaElegida);
  const cuentasDeMoneda = cuentas.filter((c) => c.moneda === monedaElegida);
  // Porcentajes que envió el núcleo para esta moneda (no hay si ninguna cuenta tiene saldo positivo)
  const participaciones = distribucion?.find((d) => d.moneda === monedaElegida)?.cuentas;

  // Arcos del anillo: cada porción empieza donde terminó la anterior.
  // pathLength=100 hace que el largo del círculo valga 100, así el porcentaje se usa directo como largo del arco.
  let acumulado = 0;
  const arcos = (participaciones ?? []).map((p, indice) => {
    const largo = Number(p.porcentaje); // solo para dibujar; el porcentaje ya viene calculado por el núcleo
    const arco = { id: p.cuenta_id, largo, inicio: acumulado, color: colorPorcion(indice) };
    acumulado += largo;
    return arco;
  });

  return (
    <section className="tarjeta grafico-distribucion">
      <h2 className="grafico-titulo">Distribución por cuenta</h2>
      <p className="grafico-subtitulo">Cómo se reparte el saldo de una moneda entre sus cuentas</p>

      {/* Botones para elegir la moneda del gráfico */}
      <FiltroOpciones
        opciones={subtotales.map((s) => ({ valor: s.moneda, etiqueta: s.moneda }))}
        valor={monedaElegida}
        onCambiar={setMoneda}
        etiquetaAccesible="Moneda del gráfico"
      />

      {/* Anillo con el subtotal en el centro */}
      <div className="grafico-anillo">
        <svg viewBox="0 0 100 100" role="img" aria-label={`Distribución del subtotal en ${monedaElegida}`}>
          {/* Anillo gris de fondo (es lo único que se ve si la moneda no tiene saldos positivos) */}
          <circle cx="50" cy="50" r={RADIO} fill="none" stroke="var(--color-gris-suave)" strokeWidth={GROSOR} />
          {/* Una porción por cuenta; se gira -90° para que la primera empiece arriba */}
          <g transform="rotate(-90 50 50)">
            {arcos.map((arco) => (
              <circle
                key={arco.id}
                cx="50"
                cy="50"
                r={RADIO}
                fill="none"
                stroke={arco.color}
                strokeWidth={GROSOR}
                pathLength={100}
                strokeDasharray={`${arco.largo} ${100 - arco.largo}`}
                strokeDashoffset={-arco.inicio}
              />
            ))}
          </g>
        </svg>
        <div className="grafico-centro">
          <p className="grafico-centro-etiqueta">Subtotal {monedaElegida}</p>
          <p className="grafico-centro-monto monto">{subtotal?.total_formateado}</p>
        </div>
      </div>

      {/* Leyenda: color, cuenta, saldo y porcentaje (las cuentas en cero o negativo van en gris y sin porcentaje) */}
      <ul className="grafico-leyenda">
        {cuentasDeMoneda.map((cuenta) => {
          const indice = participaciones?.findIndex((p) => p.cuenta_id === cuenta.id) ?? -1;
          const participacion = indice >= 0 ? participaciones?.[indice] : undefined;
          return (
            <li key={cuenta.id} className="grafico-leyenda-fila">
              <span
                className="grafico-leyenda-color"
                style={{ backgroundColor: participacion ? colorPorcion(indice) : "var(--color-gris-suave)" }}
              />
              <span className="grafico-leyenda-datos">
                <span className="grafico-leyenda-nombre">{cuenta.nombre}</span>
                <span className="grafico-leyenda-saldo monto">{cuenta.saldo_formateado}</span>
              </span>
              {participacion && <span className="grafico-leyenda-porcentaje monto">{participacion.porcentaje_formateado}</span>}
            </li>
          );
        })}
      </ul>

      {/* Sin porcentajes: ninguna cuenta de esta moneda tiene saldo positivo que repartir */}
      {!participaciones && (
        <p className="grafico-nota">No hay saldos positivos en {monedaElegida} para repartir.</p>
      )}
    </section>
  );
}

export default GraficoDistribucion

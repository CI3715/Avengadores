// CatalogoMonedas.tsx — Sección "Catálogo de monedas" de la pantalla "Monedas y tasas" (RF-CAM-01):
// una tarjeta por moneda (símbolo en un cuadro de color, código, nombre y cuántos decimales usa),
// la marca "Base" en la moneda base y el botón "Añadir moneda" para crear una moneda propia.
// El catálogo y la moneda base los entrega el núcleo; aquí solo se muestran.
import Icono from "../../componentes/comunes/Icono";
import type { MonedaDto } from "../../tipos/moneda";

interface CatalogoMonedasProps {
  monedas: MonedaDto[];
  monedaBase: string | null;   // código de la moneda base, ej. "USD"
  cargando: boolean;
  onAnadir: () => void;        // abre la ventana "Crear moneda"
}

// Cantidad de colores para el cuadro del símbolo (definidos en tasas.css); se repiten si hay más monedas
const CANTIDAD_COLORES = 5;

function CatalogoMonedas({ monedas, monedaBase, cargando, onAnadir }: CatalogoMonedasProps) {
  return (
    <section className="seccion-monedas">
      {/* Encabezado: título y descripción a la izquierda, "Añadir moneda" a la derecha */}
      <header className="seccion-encabezado">
        <div>
          <h2 className="seccion-titulo">Catálogo de monedas</h2>
          <p className="seccion-subtitulo">Incluye las monedas de fábrica y las que crees en tu dispositivo.</p>
        </div>
        <button type="button" className="boton boton--secundario" onClick={onAnadir}>
          <Icono nombre="mas" tamano={16} />
          Añadir moneda
        </button>
      </header>

      {cargando && monedas.length === 0 && <p className="tasas-cargando">Cargando monedas…</p>}

      {/* Tarjetas en dos columnas (una en pantallas angostas) */}
      <ul className="monedas-grilla">
        {monedas.map((moneda, indice) => (
          <li key={moneda.codigo} className="tarjeta tarjeta-moneda">
            {/* Cuadro con el símbolo; el color cambia según la posición en el catálogo */}
            <span className={`moneda-simbolo moneda-simbolo--${(indice % CANTIDAD_COLORES) + 1}`}>
              {moneda.simbolo}
            </span>

            <div className="tarjeta-moneda-textos">
              <p className="tarjeta-moneda-codigo">
                {moneda.codigo}
                {moneda.codigo === monedaBase && <span className="insignia insignia--base">Base</span>}
                {!moneda.es_de_fabrica && <span className="insignia insignia--neutra">Propia</span>}
              </p>
              <p className="tarjeta-moneda-nombre">{moneda.nombre}</p>
            </div>

            <span className="tarjeta-moneda-decimales">{moneda.decimales} dec.</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

export default CatalogoMonedas

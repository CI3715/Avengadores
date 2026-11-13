// BannerPatrimonio.tsx — Banner azul (color sólido) de arriba en "Mis cuentas": el patrimonio consolidado de hoy en la moneda base
// y el botón "Explorar mi patrimonio" que lleva a la pantalla Patrimonio.
// Si falta alguna tasa no hay total: dice "Conversión pendiente" con el aviso del núcleo (nunca se inventa una conversión, INV-02).
// El total y el aviso vienen del núcleo (consultar_patrimonio); aquí no se convierte ni se suma nada.
import Icono from "../../componentes/comunes/Icono";
import type { PatrimonioDto } from "../../tipos/patrimonio";
import type { ErrorApp } from "../../tipos/errores";

interface BannerPatrimonioProps {
  patrimonio: PatrimonioDto | null; // null mientras llega la primera respuesta
  error: ErrorApp | null;
  onIrAPatrimonio: () => void;      // abre la pantalla "Patrimonio"
}

function BannerPatrimonio({ patrimonio, error, onIrAPatrimonio }: BannerPatrimonioProps) {
  const total = patrimonio?.total_consolidado_formateado;

  // Cifra grande y texto de debajo según lo que haya respondido el núcleo
  let cifra = "Calculando…";
  let detalle = "Un momento, estamos revisando tus cuentas y tasas.";
  let pendiente = true; // la cifra se muestra más pequeña cuando no es un monto
  if (error) {
    cifra = "No disponible";
    detalle = error.mensaje;
  } else if (patrimonio && total) {
    cifra = total;
    detalle = "Calculado con las últimas tasas registradas, sin salir de tu dispositivo.";
    pendiente = false;
  } else if (patrimonio) {
    cifra = "Conversión pendiente";
    detalle = `${patrimonio.tasa_faltante_aviso ? `${patrimonio.tasa_faltante_aviso}. ` : ""}Tus saldos individuales siguen disponibles.`;
  }

  return (
    <section className="banner-patrimonio" aria-label="Patrimonio consolidado">
      <div className="banner-patrimonio-contenido">
        <p className="banner-patrimonio-titulo">
          <Icono nombre="destello" tamano={16} />
          Tu panorama financiero
        </p>
        <p className="banner-patrimonio-etiqueta">
          Patrimonio consolidado {patrimonio && <span>· {patrimonio.moneda_base}</span>}
        </p>
        <p className={pendiente ? "banner-patrimonio-cifra banner-patrimonio-cifra--pendiente" : "banner-patrimonio-cifra monto"}>
          {cifra}
        </p>
        <p className="banner-patrimonio-detalle">{detalle}</p>

        <button type="button" className="boton banner-patrimonio-boton" onClick={onIrAPatrimonio}>
          Explorar mi patrimonio
          <Icono nombre="siguiente" tamano={16} />
        </button>
      </div>
    </section>
  );
}

export default BannerPatrimonio

import CampoFormulario from "../../componentes/comunes/CampoFormulario";

interface SelectorRutaProps {
  id: string;
  etiqueta: string;
  accion: string;
  ruta: string | null;
  error?: string;
  textoSinSeleccion?: string;
  ocupado: boolean;
  onElegir: () => void;
  autoFocus?: boolean;
}

function SelectorRuta({ id, etiqueta, accion, ruta, textoSinSeleccion = "Ningún archivo seleccionado", error, ocupado, onElegir, autoFocus }: SelectorRutaProps) {
  return (
    <CampoFormulario etiqueta={etiqueta} htmlFor={id} error={error}>
      <div className="configuracion-selector-archivo">
        <p id={`${id}-ruta`}>{ruta ?? textoSinSeleccion}</p>
        <button
          id={id}
          type="button"
          className="boton boton--secundario"
          aria-describedby={`${id}-ruta`}
          aria-invalid={Boolean(error)}
          onClick={onElegir}
          disabled={ocupado}
          autoFocus={autoFocus}
        >
          {accion}
        </button>
      </div>
    </CampoFormulario>
  );
}

export default SelectorRuta;

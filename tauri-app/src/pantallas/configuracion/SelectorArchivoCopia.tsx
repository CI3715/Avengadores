import CampoFormulario from "../../componentes/comunes/CampoFormulario";

interface SelectorArchivoCopiaProps {
  id: string;
  etiqueta: string;
  accion: string;
  ruta: string | null;
  error?: string;
  ocupado: boolean;
  onElegir: () => void;
  autoFocus?: boolean;
}

function SelectorArchivoCopia({ id, etiqueta, accion, ruta, error, ocupado, onElegir, autoFocus }: SelectorArchivoCopiaProps) {
  return (
    <CampoFormulario etiqueta={etiqueta} htmlFor={id} error={error}>
      <div className="configuracion-selector-archivo">
        <p id={`${id}-ruta`}>{ruta ?? "Ningún archivo seleccionado"}</p>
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

export default SelectorArchivoCopia;

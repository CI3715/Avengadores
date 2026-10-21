// CampoFormulario.tsx — Campo de formulario reutilizable: etiqueta + control (input/select/lo que reciba como children) + texto de ayuda o mensaje de error en rojo. Solo muestra el error que le pasan; no valida.
import type { ReactNode } from "react";
import Icono from "./Icono";
import "./comunes.css";

interface CampoFormularioProps {
  etiqueta: string;
  /** id del control, para que la etiqueta lo enfoque al hacer clic. */
  htmlFor?: string;
  error?: string | null;
  ayuda?: string;
  children: ReactNode;
}

function CampoFormulario({ etiqueta, htmlFor, error, ayuda, children }: CampoFormularioProps) {
  return (
    <div className={error ? "campo campo--error" : "campo"}>
      <label className="campo-etiqueta" htmlFor={htmlFor}>
        {etiqueta}
      </label>

      {children}

      {error ? (
        <p className="campo-mensaje campo-mensaje--error" role="alert">
          <Icono nombre="alerta" tamano={14} />
          {error}
        </p>
      ) : (
        ayuda && (
          <p className="campo-mensaje">
            <Icono nombre="info" tamano={14} />
            {ayuda}
          </p>
        )
      )}
    </div>
  );
}

export default CampoFormulario

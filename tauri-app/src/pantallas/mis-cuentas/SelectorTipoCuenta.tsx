// SelectorTipoCuenta.tsx — Selector del tipo de cuenta con tres tarjetas (Efectivo, Banco, Billetera digital) que se comportan como botones de opción. Solo presenta y avisa la opción elegida.
// Usa los estilos compartidos .selector-tipo de componentes/comunes/comunes.css.
import Icono from "../../componentes/comunes/Icono";
import { TIPOS_CUENTA } from "./tiposCuenta";
import type { TipoCuenta } from "../../tipos/cuenta";

interface SelectorTipoCuentaProps {
  valor: TipoCuenta;                     // tipo elegido actualmente
  onCambiar: (tipo: TipoCuenta) => void; // avisa al formulario cuando se elige otro
  deshabilitado?: boolean;               // true mientras se guarda la cuenta
}

function SelectorTipoCuenta({ valor, onCambiar, deshabilitado }: SelectorTipoCuentaProps) {
  return (
    // role="radiogroup" indica a los lectores de pantalla que solo se puede elegir una opción
    <div className="selector-tipo" role="radiogroup" aria-label="Tipo de cuenta">
      {TIPOS_CUENTA.map((tipo) => {
        const elegido = tipo.valor === valor;
        return (
          <button
            key={tipo.valor}
            type="button"
            role="radio"
            aria-checked={elegido}
            // La opción elegida lleva una clase extra que la resalta
            className={elegido ? "selector-tipo-opcion selector-tipo-opcion--elegida" : "selector-tipo-opcion"}
            onClick={() => onCambiar(tipo.valor)}
            disabled={deshabilitado}
          >
            {/* El ícono tiene el mismo nombre que el tipo (efectivo, banco, billetera_digital) */}
            <Icono nombre={tipo.valor} tamano={20} />
            <span>{tipo.etiqueta}</span>
          </button>
        );
      })}
    </div>
  );
}

export default SelectorTipoCuenta

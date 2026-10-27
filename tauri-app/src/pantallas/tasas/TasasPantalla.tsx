import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import Icono from "../../componentes/comunes/Icono";
import FormularioNuevaCuenta from "./FormularioNuevaCuenta";
import { useCuentas } from "../../hooks/useCuentas";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import { useMonedas } from "../../hooks/useMonedas";


function TasasPantalla(){

    const { cuentas, subtotales, cargando, error, recargar, crearCuenta } = useCuentas();
    const { monedas, cargando: cargandoMonedas, error: errorMonedas } = useMonedas();

    // const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
    // true mientras está abierta la ventana "Nueva cuenta"
    const [formularioAbierto, setFormularioAbierto] = useState(false);
    const [moneda, setMoneda] = useState("");
    const [guardando, setGuardando] = useState(false);

    const monedaElegida = moneda || monedas[0]?.codigo || "";


    // Botón que abre el formulario; se usa arriba de la lista y en el estado vacío con distinto texto
    const botonNuevaCuenta = (texto: string) => (
        <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
        <Icono nombre="mas" />
        {texto}
        </button>
    );

    return (
        <>
            <CabeceraPagina titulo="Tasas de cambio" subtitulo={"0 tasas"} />
            
            <div className="page-contenido">
                <div>
                    <CampoFormulario
                        etiqueta="Moneda"
                        htmlFor="cuenta-moneda"
                        
                        >
                        <select
                            id="cuenta-moneda"
                            value={monedaElegida}
                            onChange={(e) => {
                            setMoneda(e.target.value);
                            
                            }}
                            disabled={cargandoMonedas}
                        >
                            {cargandoMonedas && <option value="">Cargando monedas…</option>}
                            {monedas.map((m) => (
                            <option key={m.codigo} value={m.codigo}>
                                {m.codigo} · {m.nombre} ({m.simbolo})
                            </option>
                            ))}
                        </select>
                    </CampoFormulario>

                    {<div className="mis-cuentas-barra">{botonNuevaCuenta("Nueva tasa")}</div>}
                </div>

            </div>


            
            {/* Ventana "Nueva tasa"; al crear, el hook recarga la lista */}
            {formularioAbierto && (
                <FormularioNuevaCuenta onCrear={crearCuenta} onCerrar={() => setFormularioAbierto(false)} />
            )}
        </>
    );

}

export default TasasPantalla




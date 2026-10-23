// ListaCuentas.tsx — Lista de cuentas: recibe CuentaDto[] por props y renderiza una TarjetaCuenta por cada una, en el orden que entrega el núcleo.
import TarjetaCuenta from "./TarjetaCuenta";
import type { CuentaDto } from "../../tipos/cuenta";

interface ListaCuentasProps {
  cuentas: CuentaDto[];
  onAbrirCuenta: (cuentaId: string) => void; // se pasa a cada fila para abrir el detalle
}

function ListaCuentas({ cuentas, onAbrirCuenta }: ListaCuentasProps) {
  return (
    <ul className="lista-cuentas">
      {cuentas.map((cuenta) => (
        <TarjetaCuenta key={cuenta.id} cuenta={cuenta} onAbrir={onAbrirCuenta} />
      ))}
    </ul>
  );
}

export default ListaCuentas

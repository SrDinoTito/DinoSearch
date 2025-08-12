use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

//============================ Manage_json =========================
// Herramienta para manipular Json en general, para el manejo de
// Base de datos.
//==================================================================
#[derive(Debug)]
pub struct Manage_json {
    //ruta raiz donde se buscan todos los archivos json.
    base_path: PathBuf,
}
impl Manage_json {
    /// Crea un nuevo objeto para manipular JSON con un path predefinido.
    ///
    /// El path por defecto es `"src/db/storage/data"`.
    /// Este path es usado como base para localizar los archivos JSON
    /// sobre los que se realizarán operaciones.
    ///
    /// #Ejemplo
    /// ```
    /// let manager = Manage_json::new();
    /// assert_eq!(manager.get_base_path(), Path::new("src/db/storage/data"));
    /// ```
    pub fn new() -> Self {
        Self {
            base_path: PathBuf::from("src/db/storage/data"),
        }
    }

    /// Cambia la dirección del path raíz.
    ///
    /// Este método sobrescribe la ruta base donde se buscarán los
    /// archivos JSON. No valida si la ruta existe.
    ///
    /// # Ejemplo
    /// ```
    /// let mut manager = Manage_json::new();
    /// manager.set_base_path("otra/ruta/a/base");
    /// ```
    pub fn set_base_path<P: Into<PathBuf>>(&mut self, new_path: P) {
        self.base_path = new_path.into();
    }

    /// Obtiene la ruta base actualmente configurada.
    ///
    /// Devuelve una referencia inmutable al `Path` usado como base.
    ///
    /// # Ejemplo
    /// ```
    /// let manager = Manage_json::new();
    /// let base_path = manager.get_base_path();
    /// println!("Ruta base: {:?}", base_path);
    /// ```
    pub fn get_base_path(&self) -> &Path {
        &self.base_path
    }

    /// Construye la ruta completa hacia un archivo JSON.
    ///
    /// Si `file_name` no termina en `.json`, el método lo añade automáticamente.
    /// Usa la ruta base configurada y concatena el nombre del archivo.
    ///
    /// # Ejemplo
    /// ```
    /// let manager = Manage_json::new();
    /// let full_path = manager.build_path("usuarios");
    /// assert!(full_path.ends_with("usuarios.json"));
    /// ```
    fn build_path(&self, file_name: &str) -> PathBuf {
        let mut file_name = file_name.to_string();
        if !file_name.ends_with(".json") {
            file_name.push_str(".json");
        }
        self.get_base_path().join(file_name)
    }

    /// Lee y deserializa el contenido de un archivo JSON.
    ///
    /// Recibe el nombre del archivo sin la extensión `.json`
    /// y devuelve el contenido convertido a la estructura indicada
    /// mediante `T`, que debe implementar `Deserialize`.
    ///
    /// #Errores
    /// - Si el archivo no existe.
    /// - Si el contenido no es JSON válido.
    /// - Si no se puede deserializar en el tipo especificado.
    ///
    /// #Ejemplo
    /// ```
    /// #[derive(Deserialize)]
    /// struct Usuario { nombre: String }
    ///
    /// let manager = Manage_json::new();
    /// let usuario: Usuario = manager.read_content("usuarios").unwrap();
    /// ```
    pub fn read_content<T: for<'de> Deserialize<'de>>(
        &self,
        file_name: &str,
    ) -> Result<T, Box<dyn Error>> {
        let path = self.build_path(file_name);
        let content = fs::read_to_string(&path)?;
        let data = serde_json::from_str::<T>(&content)?;
        Ok(data)
    }

    /// Verifica si un campo existe en el JSON dado.
    ///
    /// # Parámetros
    /// - `json_data`: Referencia a un `Value` ya cargado.
    /// - `field_name`: Nombre del campo a buscar.
    ///
    /// # Devuelve
    /// - `true` si el campo existe.
    /// - `false` si el campo no existe.
    ///
    /// # Ejemplo
    /// ```
    /// let json = json!({ "nombre": "Juan" });
    /// let manager = Manage_json::new();
    /// assert!(manager.field_exists(&json, "nombre"));
    /// assert!(!manager.field_exists(&json, "edad"));
    /// ```
    fn field_exists(&self, json_data: &Value, field_name: &str) -> bool {
        json_data.get(field_name).is_some()
    }

    /// Agrega o actualiza un campo en el documento JSON.
    ///
    /// - Si el campo no existe, se agrega.
    /// - Si ya existe, se reemplaza su valor.
    /// - `new_value` puede ser objeto, array, número, string o boolean.
    ///
    /// #Ejemplo
    /// ```
    /// manage.add_or_update_field("usuarios", "nombre", json!("Juan"));
    /// ```
    pub fn add_or_update_field(
        &self,
        file_name: &str,
        field_name: &str,
        new_value: Value,
    ) -> Result<(), Box<dyn Error>> {
        let path = self.build_path(file_name);

        // Si el archivo existe, lo leemos; si no, creamos un objeto vacío
        let mut json_data: Value = if path.exists() {
            let content = fs::read_to_string(&path)?;
            serde_json::from_str(&content)?
        } else {
            json!({})
        };

        // Validar que el JSON raíz sea un objeto
        if !json_data.is_object() {
            return Err("[ManageJson] El JSON raíz debe ser un objeto".into());
        }

        // Mensaje según si el campo existe o no
        if self.field_exists(&json_data, field_name) {
            println!(
                "[ManageJson] Campo '{}' encontrado, actualizando...",
                field_name
            );
        } else {
            println!(
                "[ManageJson] Campo '{}' no existe, agregando...",
                field_name
            );
        }

        // Reemplazar o agregar el campo
        json_data[field_name] = new_value;

        // Guardar cambios en el archivo
        fs::write(path, serde_json::to_string_pretty(&json_data)?)?;

        Ok(())
    }

    /// Crea un archivo JSON vacío con el nombre dado.
    ///
    /// Si el archivo ya existe, se mostrará un mensaje en consola y no se sobrescribirá.
    /// Si no existe, se creará con un objeto JSON vacío `{}` como contenido.
    ///
    /// # Parámetros
    /// - `file_name`: Nombre del archivo (con o sin `.json`).
    ///
    /// # Ejemplo
    /// ```
    /// let manager = Manage_json::new();
    /// manager.create_file("usuarios").unwrap();
    /// ```
    ///
    /// # Errores
    /// Puede devolver un error si ocurre un problema al intentar escribir el archivo.
    pub fn create_file(&self, file_name: &str) -> Result<(), Box<dyn Error>> {
        let path = self.build_path(file_name);

        if path.exists() {
            println!("[ManageJson] El archivo '{}' ya existe.", path.display());
        } else {
            fs::write(&path, "{}")?;
            println!(
                "[ManageJson] Archivo '{}' creado con éxito.",
                path.display()
            );
        }

        Ok(())
    }
}

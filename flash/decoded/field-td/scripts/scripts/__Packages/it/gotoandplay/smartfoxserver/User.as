class it.gotoandplay.smartfoxserver.User
{
   var id;
   var name;
   var variables;
   function User(id, name)
   {
      this.id = id;
      this.name = name;
      this.variables = new Object();
   }
   function getId()
   {
      return this.id;
   }
   function getName()
   {
      return this.name;
   }
   function getVariable(varName)
   {
      return this.variables[varName];
   }
   function getVariables()
   {
      return this.variables;
   }
}

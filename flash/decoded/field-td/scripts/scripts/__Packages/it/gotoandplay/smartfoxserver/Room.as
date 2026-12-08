class it.gotoandplay.smartfoxserver.Room
{
   var description;
   var game;
   var id;
   var maxUsers;
   var name;
   var priv;
   var temp;
   var updatable;
   var userCount;
   var userList;
   var variables;
   function Room(id, name, maxUsers, isTemp, isGame, isPrivate)
   {
      this.id = id;
      this.name = name;
      this.maxUsers = maxUsers;
      this.temp = isTemp;
      this.game = isGame;
      this.priv = isPrivate;
      this.updatable = false;
      this.description = "";
      this.userCount = 0;
      this.userList = new Object();
      this.variables = new Array();
   }
   function getUserList()
   {
      return this.userList;
   }
   function getUser(userId)
   {
      if(typeof userId == "number")
      {
         return this.userList[userId];
      }
      var _loc2_;
      if(typeof userId == "string")
      {
         for(var _loc4_ in this.userList)
         {
            _loc2_ = this.userList[_loc4_];
            if(_loc2_.getName() == userId)
            {
               return _loc2_;
            }
         }
      }
   }
   function getVariable(varName)
   {
      return this.variables[varName];
   }
   function getVariables()
   {
      return this.variables;
   }
   function getName()
   {
      return this.name;
   }
   function getId()
   {
      return this.id;
   }
   function isTemp()
   {
      return this.temp;
   }
   function isGame()
   {
      return this.game;
   }
   function isPrivate()
   {
      return this.priv;
   }
   function getUserCount()
   {
      return this.userCount;
   }
   function getMaxUsers()
   {
      return this.maxUsers;
   }
}

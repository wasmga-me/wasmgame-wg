class org.aswing.util.StringUtils
{
   function StringUtils()
   {
   }
   static function isString(value)
   {
      if(value == undefined)
      {
         return false;
      }
      return typeof value == "string" || value instanceof String;
   }
   static function castString(str)
   {
      if(str == undefined)
      {
         return str;
      }
      if(typeof str == "string")
      {
         return String(str);
      }
      if(str instanceof String)
      {
         return str.toString();
      }
      return null;
   }
   static function replace(targetString, oldString, newString)
   {
      return targetString.split(oldString).join(newString);
   }
   static function trimAll(targetString)
   {
      return replace(targetString," ","");
   }
   static function trimLeft(targetString)
   {
      var _loc4_ = 0;
      var _loc2_ = "";
      var _loc1_ = 0;
      while(_loc1_ < targetString.length)
      {
         _loc2_ = targetString.charAt(_loc1_);
         if(_loc2_ != " ")
         {
            _loc4_ = _loc1_;
            break;
         }
         _loc1_ = _loc1_ + 1;
      }
      return targetString.substr(_loc4_);
   }
   static function trimRight(targetString)
   {
      var _loc4_ = targetString.length - 1;
      var _loc3_ = "";
      var _loc1_ = targetString.length - 1;
      while(_loc1_ >= 0)
      {
         _loc3_ = targetString.charAt(_loc1_);
         if(_loc3_ != " ")
         {
            _loc4_ = _loc1_;
            break;
         }
         _loc1_ = _loc1_ - 1;
      }
      return targetString.substring(0,_loc4_ + 1);
   }
   static function trimOuter(targetString)
   {
      return trimLeft(trimRight(targetString));
   }
   static function getCharsArray(targetString, hasBlankSpace)
   {
      var _loc1_ = targetString;
      if(hasBlankSpace == false)
      {
         _loc1_ = trimAll(targetString);
      }
      return _loc1_.split("");
   }
   static function startsWith(targetString, subString)
   {
      return targetString.indexOf(subString) == 0;
   }
   static function endsWith(targetString, subString)
   {
      return targetString.lastIndexOf(subString) == targetString.length - subString.length;
   }
}

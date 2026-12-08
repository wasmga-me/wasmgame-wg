class org.aswing.util.ObjectUtils
{
   function ObjectUtils()
   {
   }
   static function baseClone(existObject)
   {
      var _loc2_;
      if(existObject instanceof Object)
      {
         _loc2_ = new Object();
         for(var _loc3_ in existObject)
         {
            if(existObject[_loc3_] instanceof Object)
            {
               _loc2_[_loc3_] = new Object();
               _loc2_[_loc3_] = baseClone(existObject[_loc3_]);
            }
            else
            {
               _loc2_[_loc3_] = existObject[_loc3_];
            }
         }
         return _loc2_;
      }
      return existObject;
   }
   static function isString(value)
   {
      return typeof value == "string" || value instanceof String;
   }
   static function isNumber(value)
   {
      return typeof value == "number" || value instanceof Number;
   }
   static function isBoolean(value)
   {
      return typeof value == "boolean" || value instanceof Boolean;
   }
   static function isFunction(value)
   {
      return typeof value == "function" || value instanceof Function;
   }
   static function isMovieClip(value)
   {
      return typeof value == "movieclip" || value instanceof MovieClip;
   }
}

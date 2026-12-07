class org.aswing.util.Delegate
{
   var func;
   function Delegate(f)
   {
      this.func = f;
   }
   static function create(obj, func)
   {
      var _loc3_ = new Array();
      var _loc2_ = 2;
      while(_loc2_ < arguments.length)
      {
         _loc3_[_loc2_ - 2] = arguments[_loc2_];
         _loc2_ = _loc2_ + 1;
      }
      return createWithArgs(obj,func,_loc3_);
   }
   static function createWithArgs(obj, func, args)
   {
      var _loc2_ = function()
      {
         var _loc3_ = arguments.callee.target;
         var _loc4_ = arguments.callee.func;
         var _loc2_ = arguments.concat(arguments.callee.args);
         return _loc4_.apply(_loc3_,_loc2_);
      };
      _loc2_.target = obj;
      _loc2_.func = func;
      _loc2_.args = args;
      return _loc2_;
   }
   function createDelegate(obj)
   {
      return create(obj,this.func);
   }
}

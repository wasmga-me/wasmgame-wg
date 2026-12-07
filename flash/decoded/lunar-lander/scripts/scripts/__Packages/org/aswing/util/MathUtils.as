class org.aswing.util.MathUtils
{
   static var STRING_REPRESENTABLE_MAX = 999999999999999;
   static var STRING_REPRESENTABLE_MIN = -999999999999999;
   function MathUtils()
   {
   }
   static function roundRectangle(r)
   {
      r.x = Math.round(r.x);
      r.y = Math.round(r.y);
      r.width = Math.round(r.width);
      r.height = Math.round(r.height);
      return r;
   }
   static function roundRectanglePos(r)
   {
      r.x = Math.round(r.x);
      r.y = Math.round(r.y);
      return r;
   }
   static function roundRectangleSize(r)
   {
      r.width = Math.round(r.width);
      r.height = Math.round(r.height);
      return r;
   }
   static function roundSize(s)
   {
      s.width = Math.round(s.width);
      s.height = Math.round(s.height);
      return s;
   }
   static function roundPoint(p)
   {
      p.x = Math.round(p.x);
      p.y = Math.round(p.y);
      return p;
   }
   static function max()
   {
      var _loc3_ = arguments[0];
      var _loc2_ = 1;
      while(_loc2_ < arguments.length)
      {
         if(_loc3_ < arguments[_loc2_])
         {
            _loc3_ = arguments[_loc2_];
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc3_;
   }
   static function min()
   {
      var _loc3_ = arguments[0];
      var _loc2_ = 1;
      while(_loc2_ < arguments.length)
      {
         if(_loc3_ > arguments[_loc2_])
         {
            _loc3_ = arguments[_loc2_];
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc3_;
   }
   static function getSign(n)
   {
      return n <= 0 ? (n >= 0 ? 0 : -1) : 1;
   }
   static function isTendToZero(n)
   {
      return Math.abs(n) < 1e-8;
   }
}

class util.MathDeluxe extends Math
{
   var i;
   function MathDeluxe()
   {
      super();
   }
   function roundTo(x, dec)
   {
      var _loc2_ = 1;
      this.i = 1;
      while(this.i <= dec)
      {
         _loc2_ *= 10;
         this.i++;
      }
      var _loc5_ = x * _loc2_;
      _loc5_ = Math.round(_loc5_);
      var _loc4_ = _loc5_ / _loc2_;
      return _loc4_;
   }
}

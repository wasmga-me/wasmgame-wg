class org.aswing.util.MCUtils
{
   function MCUtils()
   {
   }
   static function locationTrans(fromMC, toMC, p)
   {
      if(p == undefined)
      {
         p = new org.aswing.geom.Point();
      }
      fromMC.localToGlobal(p);
      toMC.globalToLocal(p);
      return p;
   }
   static function isMovieClipExist(mc)
   {
      return mc != undefined && mc._totalframes != undefined;
   }
   static function isTextFieldExist(tf)
   {
      return tf != undefined && tf._height != undefined;
   }
   static function pixelSnapMovieClip(mc, x, y)
   {
      pixelSnap(mc,x,y);
   }
   static function pixelSnapTextField(tf, x, y)
   {
      pixelSnap(tf,x,y);
   }
   static function pixelSnap(symbol, x, y)
   {
      var _loc1_ = new org.aswing.geom.Point(0,0);
      symbol._parent.localToGlobal(_loc1_);
      symbol._x = Math.round(x) + Math.floor(_loc1_.x) - _loc1_.x;
      symbol._y = Math.round(y) + Math.floor(_loc1_.y) - _loc1_.y;
   }
}

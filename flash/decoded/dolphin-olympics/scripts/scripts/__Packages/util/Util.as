class util.Util
{
   function Util()
   {
   }
   function pyth(dx, dy)
   {
      return Math.sqrt(dx * dx + dy * dy);
   }
   function findDist(a, b)
   {
      var _loc3_ = a._x - b._x;
      var _loc2_ = a._y - b._y;
      return this.pyth(_loc3_,_loc2_);
   }
   function checkCollision(clip1_mc, clip2_mc)
   {
      var _loc2_ = new Object();
      var _loc1_ = new Object();
      _loc2_.x = clip1_mc._x;
      _loc2_.y = clip1_mc._y;
      _loc1_.x = clip2_mc._x;
      _loc1_.y = clip2_mc._y;
      clip1_mc._parent.localToGlobal(_loc2_);
      clip2_mc._parent.localToGlobal(_loc1_);
      var _loc8_ = _loc2_.x - _loc1_.x;
      var _loc7_ = _loc2_.y - _loc1_.y;
      var _loc4_ = clip1_mc._width / 2;
      var _loc3_ = clip2_mc._width / 2;
      false;
      false;
      if(_loc8_ * _loc8_ + _loc7_ * _loc7_ <= (_loc4_ + _loc3_) * (_loc4_ + _loc3_))
      {
         return true;
      }
      return false;
   }
   function randomNum(min, max)
   {
      return min + Math.floor(Math.random() * max);
   }
   function drawCircle(target_mc, radius, fillColor, fillAlpha, strokeThickness, strokeColor)
   {
      var x = radius;
      var y = radius;
      with(target_mc)
      {
         beginFill(fillColor,fillAlpha);
         lineStyle(strokeThickness,strokeColor);
         moveTo(x + radius,y);
         curveTo(radius + x,0.41421356237309503 * radius + y,0.7071067811865476 * radius + x,0.7071067811865476 * radius + y);
         curveTo(0.41421356237309503 * radius + x,radius + y,x,radius + y);
         curveTo(-0.41421356237309503 * radius + x,radius + y,-0.7071067811865476 * radius + x,0.7071067811865476 * radius + y);
         curveTo(- radius + x,0.41421356237309503 * radius + y,- radius + x,y);
         curveTo(- radius + x,-0.41421356237309503 * radius + y,-0.7071067811865476 * radius + x,-0.7071067811865476 * radius + y);
         curveTo(-0.41421356237309503 * radius + x,- radius + y,x,- radius + y);
         curveTo(0.41421356237309503 * radius + x,- radius + y,0.7071067811865476 * radius + x,-0.7071067811865476 * radius + y);
         curveTo(radius + x,-0.41421356237309503 * radius + y,radius + x,y);
         endFill();
      }
   }
   function toDegrees(angleInRadians)
   {
      return angleInRadians / 3.141592653589793 * 180;
   }
   function toRadians(angleInDegrees)
   {
      return angleInDegrees / 180 * 3.141592653589793;
   }
}

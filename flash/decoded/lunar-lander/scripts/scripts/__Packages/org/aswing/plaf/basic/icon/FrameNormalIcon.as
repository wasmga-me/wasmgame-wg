class org.aswing.plaf.basic.icon.FrameNormalIcon extends org.aswing.plaf.basic.icon.FrameIcon
{
   var width;
   function FrameNormalIcon()
   {
      super(org.aswing.plaf.basic.icon.FrameIcon.DEFAULT_ICON_WIDTH);
   }
   function paintIcon(com, g, x, y)
   {
      var _loc2_ = this.width / 2;
      var _loc4_ = new org.aswing.graphics.SolidBrush(this.getColor());
      g.beginFill(_loc4_);
      g.rectangle(x + _loc2_ / 2 + 1,y + _loc2_ / 4 + 0.5,_loc2_,_loc2_);
      g.rectangle(x + _loc2_ / 2 + 0.5 + 1,y + _loc2_ / 4 + 1.5 + 0.5,_loc2_ - 1,_loc2_ - 2);
      g.endFill();
      g.beginFill(_loc4_);
      g.rectangle(x + _loc2_ / 4,y + _loc2_ / 2 + 1.5,_loc2_,_loc2_);
      g.rectangle(x + _loc2_ / 4 + 0.5,y + _loc2_ / 2 + 1.5 + 1.5,_loc2_ - 1,_loc2_ - 2);
      g.endFill();
   }
}

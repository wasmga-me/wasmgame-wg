class org.aswing.plaf.basic.icon.FrameMaximizeIcon extends org.aswing.plaf.basic.icon.FrameIcon
{
   var width;
   function FrameMaximizeIcon()
   {
      super(org.aswing.plaf.basic.icon.FrameIcon.DEFAULT_ICON_WIDTH);
   }
   function paintIcon(com, g, x, y)
   {
      var _loc2_ = this.width / 1.5;
      var _loc4_ = new org.aswing.graphics.SolidBrush(this.getColor());
      g.beginFill(_loc4_);
      g.rectangle(x + _loc2_ / 4,y + _loc2_ / 4,_loc2_,_loc2_);
      g.rectangle(x + _loc2_ / 4 + 1,y + _loc2_ / 4 + 2,_loc2_ - 2,_loc2_ - 3);
      g.endFill();
   }
}

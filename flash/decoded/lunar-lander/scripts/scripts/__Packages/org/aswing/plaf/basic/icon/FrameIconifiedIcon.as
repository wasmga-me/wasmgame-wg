class org.aswing.plaf.basic.icon.FrameIconifiedIcon extends org.aswing.plaf.basic.icon.FrameIcon
{
   var width;
   function FrameIconifiedIcon()
   {
      super(org.aswing.plaf.basic.icon.FrameIcon.DEFAULT_ICON_WIDTH);
   }
   function paintIcon(com, g, x, y)
   {
      var _loc3_ = this.width / 2;
      var _loc2_ = _loc3_ / 3;
      g.fillRectangle(new org.aswing.graphics.SolidBrush(this.getColor()),x + _loc2_,y + _loc3_ + _loc2_,_loc3_,_loc2_);
   }
}

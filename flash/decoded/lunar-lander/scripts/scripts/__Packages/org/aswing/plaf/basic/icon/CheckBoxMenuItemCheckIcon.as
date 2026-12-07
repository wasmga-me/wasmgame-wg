class org.aswing.plaf.basic.icon.CheckBoxMenuItemCheckIcon extends org.aswing.plaf.basic.icon.MenuCheckIcon
{
   function CheckBoxMenuItemCheckIcon()
   {
      super();
   }
   function paintIcon(com, g, x, y)
   {
      var _loc2_ = org.aswing.overflow.JMenuItem(com);
      if(_loc2_.isSelected())
      {
         g.beginDraw(new org.aswing.graphics.Pen(org.aswing.ASColor.BLACK,2));
         g.moveTo(x,y + 4);
         g.lineTo(x + 3,y + 7);
         g.lineTo(x + 7,y + 2);
         g.endDraw();
      }
   }
}

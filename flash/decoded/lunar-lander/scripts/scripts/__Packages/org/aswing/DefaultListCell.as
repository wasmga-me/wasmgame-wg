class org.aswing.DefaultListCell extends org.aswing.AbstractListCell
{
   var jlabel;
   var value;
   static var sharedToolTip;
   function DefaultListCell()
   {
      super();
      if(sharedToolTip == null)
      {
         sharedToolTip = new org.aswing.overflow.JSharedToolTip();
         sharedToolTip.setOffsetsRelatedToMouse(false);
         sharedToolTip.setOffsets(new org.aswing.geom.Point(0,0));
      }
   }
   function setCellValue(value)
   {
      this.value = value;
      this.getJLabel().setText(value.toString());
      this.__resized();
   }
   function getCellComponent()
   {
      return this.getJLabel();
   }
   function getJLabel()
   {
      if(this.jlabel == null)
      {
         this.jlabel = new org.aswing.JLabel();
         this.jlabel.setHorizontalAlignment(org.aswing.JLabel.LEFT);
         this.jlabel.setOpaque(true);
         this.jlabel.setFocusable(false);
         this.jlabel.addEventListener(org.aswing.Component.ON_RESIZED,this.__resized,this);
      }
      return this.jlabel;
   }
   function __resized()
   {
      if(this.getJLabel().getWidth() < this.getJLabel().getPreferredWidth())
      {
         this.getJLabel().setToolTipText(this.value.toString());
         org.aswing.overflow.JSharedToolTip.getSharedInstance().unregisterComponent(this.getJLabel());
         sharedToolTip.registerComponent(this.getJLabel());
      }
      else
      {
         this.getJLabel().setToolTipText(null);
         sharedToolTip.unregisterComponent(this.getJLabel());
      }
   }
}

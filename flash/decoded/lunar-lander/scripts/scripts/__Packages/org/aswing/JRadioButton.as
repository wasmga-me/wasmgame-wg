class org.aswing.JRadioButton extends org.aswing.overflow.JToggleButton
{
   var setModel;
   var setName;
   function JRadioButton(text, icon)
   {
      super(text,icon);
      this.setName("JRadioButton");
      this.setModel(new org.aswing.RadioButtonModel());
   }
   function getUIClassID()
   {
      return "RadioButtonUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingRadioButtonUI;
   }
}

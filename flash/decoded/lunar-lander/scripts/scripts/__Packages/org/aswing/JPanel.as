class org.aswing.JPanel extends org.aswing.Container
{
   var layout;
   var setName;
   function JPanel(layout)
   {
      super();
      this.setName("JPanel");
      if(layout == undefined)
      {
         layout = new org.aswing.FlowLayout();
      }
      this.layout = layout;
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.PanelUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "PanelUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingPanelUI;
   }
}
